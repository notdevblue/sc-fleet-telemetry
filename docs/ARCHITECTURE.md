# 스타 시티즌 5.0 실시간 함대 브로드캐스트 — 공개 설계서

확정된 전제만으로 고정한 공개용 설계입니다. 실시간 처리는 **Rust 에이전트 + Rust 덤프 릴레이**가 담당하고, **외부 인증 서버(HMAC-SHA256 짧은 티켓 발급기)** 는 권한 기준과 짧은 티켓 발급만 합니다. 릴레이는 DB에 쓰지 않고 페이로드를 통과시킵니다.

이 문서는 내부 호스트명, 사설 주소, 비공개 저장소 경로, 비밀값을 포함하지 않습니다. 인증 연동은 아래 티켓 계약으로만 기술합니다.

---

## 0. 고정 전제와 확인 범위

### 확정 전제

- 외부 서비스 없음. 외부 TURN, 외부 릴레이, 외부 엣지 컴퓨트를 쓰지 않고 운영 호스트 **2코어 8GB** 안에서 자체 호스팅합니다.
- 대원 IP를 서로에게 보여 주지 않습니다. P2P·홀펀칭은 쓰지 않습니다.
- 기존 함대 운영 기능과 로그 기반 경로가 있더라도, 실시간 텔레메트리는 새 경로·새 컴포넌트로만 구성합니다.
- 초경량 Rust 브로드캐스터 + Rust 로컬 에이전트.
- 외부 인증 서버는 세션, 작전 확정 참여, 지휘관 권한의 기준과 **짧은 실시간 접속 티켓 발급**만 담당합니다.
- 같은 배포 단위에 Rust 단일 바이너리 컨테이너를 두고 `/live` WebSocket을 제공합니다.
- 20Hz 구독, 정규화, proto3 미제공 판별, 디프/스로틀, 공유 프로필 필터는 **대원 PC 에이전트**가 수행합니다.
- 릴레이는 매 프레임 재가공·DB 저장을 하지 않습니다. 티켓/룸 검증 → 대원별 최신 버퍼 덮어쓰기 → 2~4Hz 룸 팬아웃 + 이벤트 즉시 전달 + 드릴다운 온디맨드만 합니다.
- 클라이언트와 서버는 같은 Rust workspace에 둡니다. 파운데이션은 `shared/`, `server/`, `client/`에 두고, 게임별 구현은 `adapters/`에만 둡니다. 서버 런타임은 `shared/*`와 `server/core`만 조립하고, 스키마·정규화는 `adapters/starcitizen`만 담당합니다.

### 이 설계가 기대는 확인된 사실

공식 SDK `sc-5.0.4` 기준입니다.

- 로컬 gRPC `127.0.0.1:2942`, 평문, 기본 20Hz, `authorization: Bearer <passphrase>`.
- 스키마 패키지 `sc.game.telemetry.v1`. 서브프레임은 해당할 때만 존재합니다.
- `TriggerGameAction`은 게임 옵션 Actions가 켜져 있을 때만 동작합니다.

아래 수치는 **실측이 아닌 설계 추정**입니다. LIVE 프레임 크기와 2코어 실부하는 Phase 0에서 재야 합니다.

### 라이선스

SDK 라이선스 제5조와 `SCHEMAS.md`는 텔레메트리를 기기 안에 두고, 플레이어 간 수집·집계는 게임 이용약관의 적용을 받는다고 적습니다. 이번 시스템은 작전 참여자끼리 상태를 공유하므로, **구현 전에 약관 검토가 Phase 0의 선행 조건**입니다. 아래 동의·최소 공유는 그 검토를 통과한다는 보장이 아닙니다.

스키마 원본과 고지는 `proto/starcitizen/5.0.4/`에 있습니다.

---

## 1. 확정 아키텍처와 배포 구성

### 1.1 구성 요소

```
[대원 PC]
  SC 5.0  ──gRPC 127.0.0.1:2942──►  Rust 에이전트
                                      │ 정규화·presence·디프·스로틀·공유필터
                                      │ WSS 업링크 (요약/이벤트/상세)
                                      ▼
[운영 호스트 2코어 8GB]
  리버스 프록시 :443
    / , /api , 정적 자산  ──►  기존 함대 앱
    /live                 ──►  Rust 덤프 릴레이

  외부 인증 서버 : 세션·확정 참여·지휘관 확인 → HMAC-SHA256 짧은 티켓 발급
  릴레이         : 티켓 서명 검증 → 룸 버퍼 → 팬아웃
  인증 서버 DB   : 기존 저장소. 릴레이는 접속하지 않음

[대원 브라우저]
  기존 세션으로 인증 서버에서 티켓 수령 → WSS /live 구독
```

역할 분리:

| 구성 | 하는 일 | 하지 않는 일 |
|---|---|---|
| 외부 인증 서버 | 로그인, 작전 권한, 티켓 발급, 공유 프로필 저장(선택), 페어링 코드 | 20Hz 수신, 팬아웃, 프레임 저장 |
| Rust 에이전트 | 로컬 gRPC, 정규화, 필터, 업링크 | 서버에 passphrase 전송, 게임 액션 호출 |
| Rust 릴레이 | 티켓 검증, 룸, 버퍼, 팬아웃, 상세 수요 신호 | 텔레메트리 의미 해석, DB 읽기/쓰기, 권한 DB 조회 |
| 웹 | 티켓 요청, 상황판 렌더 | 다른 대원 PC에 직접 접속 |

대원 브라우저는 릴레이만 봅니다. 다른 대원의 IP는 웹·에이전트·릴레이 어디에도 실리지 않습니다. 프록시가 릴레이에 넘기는 `X-Forwarded-For`는 운영 로그용이며, 룸 메시지에는 넣지 않습니다.

### 1.2 컨테이너 배치

기존 함대 앱 서비스는 유지하고, 서버만 추가합니다. 공개 예시는 `deploy/docker-compose.example.yml`이고, 이미지 빌드는 `server/runtime/Dockerfile`입니다.

운영 원칙:

- 릴레이 컨테이너는 인증 서버 DB에 붙지 않습니다. DB 접속 문자열을 주지 않습니다.
- `LIVE_TICKET_SECRET`만 인증 서버와 공유합니다. 기존 세션 비밀값과 분리합니다.
- 메모리 상한 512MB, CPU 0.75는 2코어 호스트에서 기존 앱·DB·프록시 여유를 남기기 위한 설계값입니다. Phase 0 실측 후 조정합니다.
- 릴레이 포트는 호스트에 열 수 있으나, 방화벽에서는 리버스 프록시만 접근하게 두는 것을 권합니다. 공개 진입은 443의 `/live`만 사용합니다.

### 1.3 `/live` WebSocket 프록시

기존 앱 location은 그대로 두고 `/live`만 추가합니다. 공개 예시는 `deploy/nginx-live.example.conf`에 있습니다.

`proxy_read_timeout`을 길게 두는 이유는 작전 중 WebSocket이 수 시간 유지되기 때문입니다. 실제 생존 확인은 릴레이 하트비트가 담당합니다.

로컬 개발 서버도 `/api`와 같이 `/live`를 릴레이로 프록시합니다. 브라우저는 항상 같은 출처의 `/live`만 엽니다.

### 1.4 외부 인증 서버 ↔ 릴레이 티켓: DB 없는 검증

릴레이는 세션 테이블을 보지 않습니다. 외부 인증 서버가 권한을 확인한 뒤 **짧은 HMAC-SHA256 서명 티켓**을 주고, 릴레이는 서명·만료·클레임만 봅니다.

인증 서버의 로그인 방식, 세션 저장소, 내부 API 경로는 이 저장소의 범위가 아닙니다. 릴레이가 요구하는 계약만 고정합니다.

#### 티켓 형식

바이너리 또는 compact 토큰. 권장 클레임:

| 클레임 | 의미 |
|---|---|
| `v` | 티켓 버전 `1` |
| `mid` | 멤버 식별자. 릴레이에는 불투명 값 |
| `oid` | 작전/룸 식별자 |
| `role` | `pub` 에이전트 송신 / `sub` 웹 열람 / `both` 웹에서 본인 미리보기 |
| `cmd` | 해당 작전 지휘관 여부 |
| `cs` | 콜사인. 릴레이가 DB 없이 표시 |
| `iat`, `exp` | 발급·만료. **TTL 60초** |
| `jti` | 1회용에 가까운 난수. 릴레이는 최근 `jti`만 메모리에 짧게 보관해 재사용을 줄임 |
| `sch` | 허용 스키마. 예: `sc.game.telemetry.v1` |

서명: `HMAC-SHA256(LIVE_TICKET_SECRET, payload)`. 검증은 상수 시간 비교입니다.

세션 쿠키를 릴레이에 보내지 않습니다. 에이전트에도 웹 세션을 넣지 않습니다.

#### 발급 흐름

웹 열람:

1. 브라우저가 기존 세션으로 인증 서버에 열람 티켓을 요청합니다. `role`은 `sub`입니다.
2. 인증 서버가 활성 계정과 작전을 확인합니다.
3. 작전이 종료되지 않았고, 요청자가 확정 참여자이거나 해당 작전 지휘관이면 티켓을 발급합니다.
4. 브라우저가 `wss://…/live`에 접속해 첫 프레임으로 티켓을 제출합니다.

에이전트 송신:

1. 최초 1회, 웹에서 페어링합니다. 인증 서버가 에이전트용 **디바이스 토큰**을 발급합니다. 이 토큰의 해시만 인증 서버가 보관합니다. 릴레이는 이 토큰을 모릅니다.
2. 에이전트는 송신 직전에 인증 서버에 디바이스 토큰과 작전 식별자를 보내 송신 티켓을 요청합니다.
3. 인증 서버가 디바이스 토큰·계정 활성·확정 참여 또는 지휘관을 확인한 뒤 `role: "pub"` 티켓을 줍니다.
4. 에이전트가 릴레이에 티켓으로 접속합니다.

디바이스 토큰 검증은 인증 서버만 합니다. 릴레이 접속 검증은 티켓만으로 끝납니다.

인증 서버가 제공해야 하는 최소 계약:

- 열람 티켓 발급
- 에이전트 페어링 시작·완료
- 에이전트 송신 티켓 발급
- 디바이스 토큰 폐기
- 선택: 본인 공유 프로필 조회·저장
- 선택: 즉시 퇴장이 필요할 때 릴레이 내부 포트로 서명된 `Kick { oid, mid }`

#### 연결 유지와 권한 회수

티켓 TTL은 접속 순간에만 씁니다. 작전이 2시간이면 연결 중에 티켓이 만료됩니다. 그래서:

- 연결이 성립하면 릴레이는 그 소켓을 유지합니다.
- 웹·에이전트는 **45초마다** 인증 서버에서 새 티켓을 받아 같은 소켓으로 `Reauth`를 보냅니다.
- 참여 취소·작전 종료·계정 비활성화 뒤에는 인증 서버가 새 티켓을 거절합니다. 릴레이는 재인증 실패 또는 90초 무재인증 시 소켓을 끊습니다.
- 즉시 끊기가 필요하면 인증 서버가 릴레이의 **내부 전용** 포트로 서명된 `Kick { oid, mid }`를 보냅니다. 이 포트는 내부 네트워크에만 열고 호스트·공개 프록시에 공개하지 않습니다.

이 방식이면 평시 검증은 DB 없이 끝나고, 권한 회수는 최대 재인증 주기 안에 반영됩니다. Kick이 있으면 즉시 반영됩니다.

릴레이가 기억하는 것은 룸 멤버십과 소켓뿐입니다. 재시작하면 모든 클라이언트가 새 티켓으로 다시 붙고, 에이전트가 키프레임을 다시 올립니다.

---

## 2. 저장소와 Rust workspace

실시간 본체는 이 저장소에 둡니다. 티켓 발급과 상황판 화면은 기존 함대 앱의 가장자리에만 붙입니다.

### 2.1 디렉터리와 레이어

앱 바이너리는 루트에 두지 않습니다. 파운데이션은 `shared/`, `server/`, `client/`에 두고, 게임별 구현은 `adapters/`에 격리합니다. 파운데이션 폴더와 크레이트 이름에는 특정 게임·앱 이름을 넣지 않습니다. 각 크레이트 `src/` 안에서도 책임이 다른 코드를 한 폴더에 평평하게 두지 않습니다.

```
sc-fleet-telemetry/
  shared/
    types/                       shared-types. 식별자, 프레즌스
      src/identity/
      src/presence/
    protocol/                    shared-protocol. 프레임, 제어 메시지, 채널
      src/frame/
      src/control/
    auth/                        shared-auth. 티켓 클레임, 역할, 검증 계약
      src/ticket/
  server/
    core/                        server-core. 룸 엔진
      src/membership/
      src/routing/
      src/demand/
      src/lifecycle/
      src/engine/
    runtime/                     composition root. CLI · 설정 · wiring만
      Dockerfile
      src/main.rs
      src/cli/
      src/config/                ServerConfig + 런타임 기본값 SSOT
      src/bootstrap/
  client/
    core/                        client-core. 수집·정규화·필터·전송 파이프라인
      src/collect/
      src/normalize/
      src/filter/
      src/transport/
    runtime/                     composition root. CLI · 설정 · wiring만
      src/main.rs
      src/cli/
      src/config/                ClientConfig
      src/bootstrap/
  adapters/
    starcitizen/                 adapter-starcitizen. SC 5.0 수집·스키마·매핑
      src/schema/                태그, proto 경로, 로컬 엔드포인트 SSOT
      src/collect/
      src/norm/
  proto/starcitizen/5.0.4/       공식 api.proto · types.proto 고정 복사
  fixtures/telemetry/            mock 재생용 캡처
  deploy/                        Compose · Nginx 공개 예시
  docs/                          공개 설계서
  Cargo.toml                     workspace 멤버·패키지 메타·의존성 SSOT
```

workspace 멤버: `shared/types`, `shared/protocol`, `shared/auth`, `server/core`, `server/runtime`, `client/core`, `client/runtime`, `adapters/starcitizen`.

### 2.2 단방향 의존성

| 크레이트 | 의존해도 되는 것 | 의존하면 안 되는 것 |
|---|---|---|
| `shared-types` | 표준 라이브러리 | 다른 workspace 크레이트 |
| `shared-protocol` | `shared-types` | `server/*`, `client/*`, `adapters/*`, `shared-auth` |
| `shared-auth` | `shared-types` | `server/*`, `client/*`, `adapters/*`, `shared-protocol` |
| `server-core` | `shared-*` | `client/*`, `adapters/*`, `server-runtime` |
| `server-runtime` | `server-core`, `shared-*` | `client/*`, `adapters/*` |
| `client-core` | `shared-*` | `server/*`, `adapters/*` |
| `adapter-starcitizen` | `client-core`, `shared-*` | `server/*` |
| `client-runtime` | `client-core`, `shared-*`, `adapter-starcitizen` | `server/*` |

규칙:

- `shared/*`는 `server/*`, `client/*`, `adapters/*`를 절대 의존하지 않습니다.
- `server/*`는 `shared/*`만 의존합니다. `client/*`, `adapters/*`를 절대 의존하지 않습니다.
- `client-core`는 `shared/*`만 의존합니다. 게임 스키마와 수집 구현은 어댑터에 둡니다.
- `adapter-starcitizen`은 파운데이션만 참조합니다. 서버 크레이트를 의존하지 않습니다.
- `server-runtime`은 proto 디코더와 정규화 크레이트를 넣지 않습니다. 그래야 서버가 페이로드를 깊게 열 수 없습니다.
- `client-runtime`은 `client-core`, `shared-*`, `adapter-starcitizen`을 조립하는 composition root입니다.
- 웹은 proto를 모릅니다. 클라이언트가 만든 요약/상세 바이트를 표시 모델로만 읽습니다. **권장: 클라이언트가 요약·상세 모두 표시용 바이너리(또는 compact JSON)로 올리고, 서버는 바이트만 전달**합니다. 웹 번들에 proto 런타임을 넣지 않습니다.

### 2.3 단일 관리 지점

| 항목 | 유일한 정의 위치 |
|---|---|
| workspace 멤버, 패키지 버전/edition/license, 크레이트 path | 루트 `Cargo.toml`의 `[workspace]`, `[workspace.package]`, `[workspace.dependencies]` |
| 하위 패키지 메타데이터와 내부 의존성 | 각 `Cargo.toml`의 `.workspace = true` |
| 슬롯/룸 식별자, 프레즌스 | `shared/types` (`shared-types`) |
| 프로토콜 버전, 매직 바이트, 채널/종류/플래그, 페이로드 상한, 수요 메시지 | `shared/protocol` (`shared-protocol`) |
| 티켓 버전·TTL, 클레임, 역할, 검증 계약 | `shared/auth` (`shared-auth`) |
| 스키마 태그, protobuf 패키지, 공식 로컬 엔드포인트 | `adapters/starcitizen` |
| 서버 bind, 틱, 타임아웃, 룸/멤버/연결 상한 | `server/runtime/src/config/defaults.rs` + `ServerConfig` |
| 클라이언트 mock/endpoint 바인딩 | `client/runtime/src/config` (`ClientConfig`) |

런타임 값은 앱과 여러 모듈에 흩뿌리지 않습니다. 페이로드 상한, 채널, 종류, 슬롯, 티켓처럼 서버와 클라가 같이 쓰는 값은 `shared/*`에만 둡니다.

공식 crate를 git 의존할 수도 있지만, 운영 빌드 재현을 위해 proto를 `proto/starcitizen/5.0.4`로 vendoring합니다. 라이선스 고지 파일을 함께 둡니다.

현재 트리는 뼈대입니다. 스키마 코드 생성, 소켓 런타임, 티켓 검증 구현은 이후 Phase에서 붙입니다.

### 2.4 기존 앱에 붙는 최소 접점

인증 서버 쪽 계약만 추가합니다. 참여·편성·준비 확인 등 기존 작전 API는 그대로 둡니다.

웹 쪽 최소 접점:

- 작전 실시간 상황판
- 작전 상세·지휘관 화면에서 진입 링크
- 설정 또는 상황판의 에이전트 연결

### 2.5 로컬 실행

에이전트 개발:

```text
cargo run -p client-runtime -- --mock
cargo run -p client-runtime -- --endpoint 127.0.0.1:2942
```

서버 뼈대:

```text
cargo run -p server-runtime -- --health
```

Windows 대원 배포물은 `client-runtime` 릴리스 바이너리입니다. 운영 이미지에는 클라이언트를 넣지 않습니다. 이미지는 `server/runtime/Dockerfile`로 빌드합니다.

이후 통합 앱의 로컬 실행에 실시간을 붙일 때는 릴레이와 mock 퍼블리셔를 같은 와이어로 기동합니다. 게임이 없어도 상황판을 볼 수 있게 하는 것이 목표입니다.

---

## 3. 와이어 프로토콜 명세

전송은 WebSocket **binary**입니다. 텍스트 JSON은 쓰지 않습니다. 릴레이가 여는 것은 **바깥 봉투 헤더뿐**이고, 안쪽 페이로드는 복사만 합니다.

### 3.1 공통 봉투

고정 헤더 24바이트 + 가변 페이로드. 엔디안은 little-endian.

```
offset  size  field
0       2     magic        0x53 0x4C  ('S','L')
2       1     ver          프로토콜 버전 = 1
3       1     kind         메시지 종류
4       1     channel      0=ctrl 1=summary 2=event 3=detail 4=hello
5       1     flags        bit0 keyframe, bit1 stale, bit2 privacyApplied
6       2     headerLen    확장 헤더 길이
8       4     memberSlot   룸 안 슬롯. 접속 전에는 0
12      4     seq          송신자 단조 증가
16      4     payloadLen
20      4     crc32c       헤더 일부+페이로드. 손상 프레임 폐기
24      n     ext header   필요 시
...     n     payload      릴레이는 불투명 바이트
```

`kind` 예:

| kind | 방향 | 이름 |
|---|---|---|
| 1 | C→S | Hello |
| 2 | C→S | Reauth |
| 3 | 양방향 | Heartbeat |
| 4 | A→S | PubSummary |
| 5 | A→S | PubEvent |
| 6 | A→S | PubDetail |
| 7 | A→S | PubKeyframe |
| 8 | S→W | RoomSnapshot |
| 9 | S→W | RoomTick |
| 10 | S→W | RoomEvent |
| 11 | S→W | DetailFrame |
| 12 | W→S | DetailSubscribe |
| 13 | W→S | DetailUnsubscribe |
| 14 | S→A | DetailDemand |
| 15 | S→C | Kick / Error |
| 16 | S→W | Presence |

규칙:

- 한 WebSocket 메시지 = 봉투 하나
- 최대 페이로드: 요약 2KiB, 이벤트 1KiB, 상세 16KiB, 스냅샷 256KiB. 초과 시 해당 연결 종료
- 릴레이는 `magic/ver/kind/channel/payloadLen/crc`만 검사합니다. 요약 안의 실드 값 같은 필드는 읽지 않습니다.
- `flags.privacyApplied`는 에이전트가 공유 필터를 적용했다는 표시입니다. 릴레이는 이 비트가 없는 `pub` 프레임을 거절합니다. 필터의 내용 자체는 에이전트 책임입니다. 웹 설정 변경은 인증 서버에 저장되고, 에이전트가 다음 키프레임부터 적용합니다.

Hello 페이로드(클라이언트가 작성, 릴레이가 **이 메시지만** 해석):

```
ticket bytes
clientKind     1=agent 2=web
schemaTag      "sc-5.0.4"
agentVersion
operationId    티켓 oid와 일치해야 함
```

Hello 성공 시 릴레이가 `memberSlot`을 부여합니다. 이후 업링크는 슬롯으로 식별합니다. 콜사인·memberId는 스냅샷의 룸 메타에만 넣고, 매 틱마다 반복하지 않습니다.

### 3.2 에이전트 → 서버 업링크

에이전트 내부 파이프라인:

```
gRPC 20Hz
  → 스키마 디코드
  → presence 맵 작성 (서브메시지 부재, optional 부재, unspecified enum)
  → 공유 프로필로 필드 제거
  → 요약 투영 / 이벤트 추출 / 상세 전체
  → 디프. 변경 없으면 요약 생략
  → 채널별 주기 상한
  → 봉투 작성 후 송신
```

채널:

| 채널 | 내용 | 주기 | 키프레임 |
|---|---|---|---|
| summary | 상황판 요약에 필요한 투영값만 | 변경 시, 최대 4Hz | 5초마다 또는 재접속 직후 전체 요약 |
| event | spawn/dead/downed/respawn/seat + 경보 상승(hit/misl) | 발생 즉시, 최대 20/s | 해당 없음. 유실 방지를 위해 seq 필수 |
| detail | 공유가 허용된 5.0 전 필드 + presence | **수요가 있을 때만** 최대 8Hz | 구독 시작 시 전체 상세 1회 |
| ctrl | heartbeat, demand ack | 5초 heartbeat | — |

요약 페이로드에 넣는 항목(에이전트가 이미 필터한 값):

- 연결·게임 상태, locomotion, seat, crew role, operator mode
- 위치 계층 말단, armistice
- 함선 이름/클래스, master mode, landed
- shield level/faces, hull, annunciator hit/misl
- quantum state, destination, eta
- hydrogen/quantum fuel, 전원 이상 비트
- health/oxygen 비율
- 마지막 event seq

상세 페이로드는 드릴다운용 전 필드입니다. `force_feedback`는 기본 제외입니다. Debug는 공유 프로필이 켜진 경우만 넣습니다.

하트비트: 5초. 릴레이는 15초 무수신이면 `stale`, 30초면 연결 종료 후 슬롯을 `disconnected`로 표시합니다. 마지막 요약 버퍼는 유지하고 값에 stale 플래그만 올립니다. 0으로 지우지 않습니다.

시퀀스: 채널마다 따로 증가합니다. 같은 seq 재전송은 릴레이가 버립니다. 이벤트 seq 공백이 보이면 웹은 “일부 이벤트 누락 가능”만 표시하고, 에이전트는 재접속 후 최근 이벤트 링(최대 32개)을 키프레임에 포함합니다.

### 3.3 서버 → 웹 다운링크

접속 직후:

1. `RoomSnapshot`: 룸 메타(작전 id, 틱 Hz, 멤버 슬롯↔콜사인↔역할) + 각 슬롯의 최신 summary 바이트 + 최근 이벤트 링 + presence
2. 이후 `RoomTick` 2~4Hz. 기본 **4Hz**
3. 이벤트는 틱을 기다리지 않고 `RoomEvent`로 즉시
4. 상세 구독 중인 웹에만 `DetailFrame` 최대 8Hz

`RoomTick` 구성:

```
tickSeq
serverTimeMs
changedCount
repeat:
  memberSlot
  flags          live/stale/disconnected/privacy
  summaryLen
  summaryBytes   에이전트가 올린 최신 요약 그대로
```

변경이 없는 슬롯은 틱에서 빼도 됩니다. 웹은 마지막 값을 유지합니다. 2초마다 한 번은 전체 슬롯을 넣어 신규 상태와 어긋남을 막습니다.

웹은 요약 바이트를 해석해 카드를 그립니다. 릴레이는 카드 의미를 모릅니다.

Presence 메시지: 슬롯의 live/stale/disconnected/left. 참여 취소로 Kick되면 `left`.

### 3.4 드릴다운 온디맨드

목표: 아무도 대원 X의 상세를 보지 않으면, X의 에이전트는 상세 스트림을 올리지 않습니다. 서버가 실수로 받아도 버립니다.

```
웹                릴레이                     에이전트 X
 | DetailSubscribe(X) |                           |
 |------------------->| refcount[X] += 1          |
 |                    | 0→1 이면 DetailDemand(on) |
 |                    |-------------------------->|
 |                    |                           | 상세 키프레임 1회
 |                    | PubDetail keyframe        |
 |                    |<--------------------------|
 | DetailFrame        |                           |
 |<-------------------|                           |
 |                    | 이후 최대 8Hz PubDetail    |
 | DetailUnsubscribe  |                           |
 |------------------->| refcount[X] -= 1          |
 |                    | 1→0 이면 DetailDemand(off)|
 |                    |-------------------------->|
 |                    |                           | 상세 송신 중지
```

세부 규칙:

- 구독은 웹 연결당 동시에 **1명**만. 다른 대원을 누르면 이전 구독을 자동 해제합니다.
- 같은 대원을 여러 웹이 보면 refcount만 증가합니다. 에이전트는 한 번만 올립니다.
- 웹 소켓이 끊기면 그 연결의 구독을 모두 해제합니다.
- `DetailDemand(off)` 이후 도착한 `PubDetail`은 릴레이가 **드롭**합니다. 에이전트 중지를 기다리지 않습니다.
- 수요가 없는데 상세를 계속 올리면 드롭 카운트를 올리고, 초당 상한을 넘기면 에이전트 연결을 끊습니다.
- 상세 구독 중인 웹이 느리면 상세는 최신 1장만 남기고 중간 프레임을 버립니다. 요약 틱과 이벤트는 별도 큐입니다.
- 지휘관이든 대원이든 상세에 보이는 필드는 **대상 대원의 공유 프로필**을 따릅니다. 에이전트가 이미 걸러서 올립니다.

이 제어 덕분에 50명이 요약만 볼 때 업링크는 요약+이벤트만 남습니다.

### 3.5 재접속

- 에이전트: 지수 백오프, 최대 5초. 재접속 후 Hello → 요약 키프레임 → 이벤트 링. 상세는 Demand가 다시 올 때만.
- 웹: 끊기면 새 티켓을 받아 재접속하고 `RoomSnapshot`으로 화면을 다시 그립니다.
- 릴레이 재시작: 모든 룸이 비므로 클라이언트가 재접속합니다. 작전 권한은 인증 서버 티켓으로 다시 확인됩니다.
- 게임 스트림만 끊기고 에이전트-릴레이는 살아 있으면, 에이전트가 summary에 `gameLink=down`을 넣고 마지막 값을 유지합니다.

---

## 4. 2코어 8GB 기준 리소스 추정과 방어 로직

### 4.1 추정 전제

실측 전 설계값입니다.

- 송신 에이전트 = 열람 웹 = N. 최악으로 전원이 상황판을 연 경우
- 요약 업링크 4Hz × 400B, 이벤트는 평균적으로 작음
- 룸 틱 4Hz, 변경 슬롯 위주. 계산은 보수적으로 매 틱 전원 요약을 넣는 경우
- 상세는 동시에 최대 3명이 서로 다른 대상을 8Hz × 2KiB로 봄
- 릴레이는 페이로드를 디코드하지 않고 최신본만 교체
- 기존 함대 앱·프록시·DB가 같은 호스트에 있음. DB가 다른 호스트에 있어도 앱 호스트는 2코어 8GB

### 4.2 인원별 추정

| N | 업링크 합 | 요약 팬아웃 | 상세 추가 | 릴레이 RSS | 릴레이 CPU |
|---|---|---|---|---|---|
| 10 | ~20 KB/s | ~80 KB/s | ~50 KB/s | 40–80 MB | 한 코어의 5% 안팎 |
| 30 | ~55 KB/s | ~0.6 MB/s | ~50 KB/s | 60–120 MB | 한 코어의 10–20% |
| 50 | ~90 KB/s | ~1.6 MB/s | ~50 KB/s | 80–160 MB | 한 코어의 20–35% |

비교용 최악: 50명이 20Hz 전체 프레임을 전원에게 보내면 송신만 수백 MB/s가 되어 이 호스트로는 불가능합니다. 위 표는 에이전트 스로틀 + 룸 틱 + 상세 온디맨드를 전제로 합니다.

메모리 상한 설계:

- 룸 최대 8, 룸당 멤버 64, 전체 연결 256
- 슬롯당 최신 summary 2KiB + detail 16KiB + 이벤트 링
- 연결당 송신 큐 상한 64KiB. 넘으면 해당 웹만 끊고 재접속 유도
- 프로세스 RSS가 384MB를 넘으면 새 룸 생성을 거절하고 기존 룸은 유지
- Compose `mem_limit: 512m`로 호스트 OOM이 기존 앱까지 번지지 않게 함

대역폭 1.6MB/s는 호스트 NIC에는 작지만, 대원 쪽 업링크는 에이전트당 수 KB/s 수준입니다. 상세를 연 사람만 추가 수신이 있습니다.

### 4.3 느린 클라이언트 백프레셔

- 웹 소켓마다 송신 큐를 둡니다.
- 큐가 차면 **RoomTick은 최신 1개만** 남기고 이전 틱을 버립니다.
- `RoomEvent`와 `RoomSnapshot`은 버리지 않습니다. 이벤트 큐까지 차면 그 웹만 연결 종료합니다.
- 에이전트 업링크가 요약 4Hz·상세 8Hz·이벤트 20/s를 넘기면 초과분을 드롭하고, 지속되면 연결 종료합니다.
- 한 느린 웹이 룸 전체 틱 생성을 막지 않게, 팬아웃은 연결별 큐에 넣고 바로 다음 연결로 넘어갑니다.

### 4.4 스테일·재접속

| 상태 | 조건 | 화면 |
|---|---|---|
| live | 최근 5초 안 요약 또는 하트비트 | 정상 |
| stale | 15초 무수신 | 마지막 값 유지, “지연” |
| disconnected | 30초 무수신 또는 소켓 종료 | 마지막 값 유지, “끊김” |
| left | 권한 상실·작전 종료 | 카드 제거 또는 “이탈” |

게임만 메뉴로 나가면 에이전트는 연결을 유지한 채 `game.state=FRONT_END` 요약을 올립니다. 이것을 네트워크 끊김과 구분합니다.

### 4.5 기타 방어

- Hello 전 5초 안에 티켓이 없으면 종료
- 잘못된 티켓 반복 시 접속 원본에 대한 속도 제한. 이 값은 릴레이 내부 제한에만 쓰고 다른 대원에게 전달하지 않음
- 한 `mid`의 `pub` 연결은 작전당 1개. 새 연결이 오면 이전 에이전트 연결을 교체
- 한 `mid`의 `sub` 연결은 탭 여러 개를 허용하되 상한 3
- 작전 종료 티켓은 인증 서버가 발급하지 않음. 이미 열린 룸은 Kick 또는 재인증 실패로 닫고 메모리 버퍼를 즉시 비움
- 릴레이 로그에는 memberId, operationId, kind, 바이트 수만 남김. 페이로드·passphrase·티켓 원문은 남기지 않음

---

## 5. 보안·프라이버시·온보딩 요약

### 5.1 비밀값

- SC passphrase는 에이전트 OS 자격 증명 저장소에만 둡니다. 인증 서버·릴레이·웹·로그로 보내지 않습니다.
- 로컬 gRPC는 `127.0.0.1`만 허용합니다. 게임 옵션 Local Services Access는 Local Only로 안내합니다.
- 연결이 평문이므로 같은 PC의 다른 프로그램이 읽을 수 있다는 점을 첫 실행 고지에 넣습니다.
- `LIVE_TICKET_SECRET`은 서버 환경 변수에만 둡니다. 에이전트 배포물에 넣지 않습니다.

### 5.2 TriggerGameAction 원천 차단

- 에이전트는 `TelemetryStream`만 호출합니다. `TriggerGameAction`·`ListTriggerableActions` 코드를 넣지 않습니다.
- 릴레이·웹에 게임 액션 API와 버튼을 두지 않습니다.
- 온보딩에서 Game Telemetry Actions는 끄라고 안내합니다.
- 상황판 갱신이 게임 입력으로 이어지지 않습니다.

### 5.3 열람·송신 권한

- 열람: 해당 작전 확정 참여자 또는 그 작전 지휘관. 대기·일반 함대원은 불가.
- 송신: 확정 참여자이거나, 지휘관이면서 본인도 확정 참여인 경우. 지휘관이 참여하지 않았다면 열람만 가능.
- 용병은 해당 작전 확정 참여자이면 동일합니다.
- 개발자 보기 전환은 열람만 가능하고, 페어링·공유 설정 변경은 막습니다.
- 작전 종료 이후 실시간 룸을 닫고 메모리 상태를 폐기합니다. 기본은 사후 저장 없음입니다.

### 5.4 공유 프로필

에이전트가 송신 전에 적용합니다.

| 그룹 | 기본 |
|---|---|
| 연결, 위치, 좌석·역할, 함선, 실드·선체, 경보, 퀀텀, 연료·전원, 바이탈, 다운/사망 | 공유 |
| aUEC, 추적 계약, CrimeStat, 중독 수치 | 비공유 |
| Debug Info | 비공유. 샤드 이름만 별도 허용 가능 |
| force_feedback | 송신하지 않음 |

본인 에이전트 화면에서는 전체를 볼 수 있습니다. 다른 대원에게 가는 바이트는 필터 이후 값만 포함합니다. 지휘관도 비공개 필드를 볼 수 없습니다.

### 5.5 대원 온보딩

1. 웹 상황판에서 Windows 에이전트를 받습니다.
2. 첫 실행에서 읽는 데이터, 서버로 가는 항목, 저장하지 않는 항목, 게임 액션을 쓰지 않는다는 점을 고지합니다.
3. 게임에서 Game Telemetry를 켭니다. Actions는 끕니다. Local Only를 유지합니다.
4. Passphrase를 복사해 에이전트에만 붙여 넣습니다. 에이전트가 로컬 연결을 시험합니다.
5. 웹에서 페어링 코드를 받아 에이전트에 입력합니다.
6. 참가할 작전을 고르고 공유 프로필을 확인한 뒤 송신을 시작합니다.
7. 상황판에 본인 카드가 연결됨으로 바뀌면 완료입니다.

실패 문구는 게임 미실행, 텔레메트리 꺼짐, passphrase 불일치, 페어링 만료, 작전 미확정, 다른 작전으로 이미 송신 중으로 나눕니다.

---

## 6. 실행 로드맵

구현은 Phase 0의 약관 결론과 실측이 끝난 뒤에만 시작합니다.

### Phase 0 — 실측과 최소 결정

LIVE 5.0 사전 실측과 약관 항목은 [`PHASE0_CHECKLIST.md`](PHASE0_CHECKLIST.md)에 모아 두었습니다.

MVP 착수 전 최소 결정:

1. 약관·라이선스 검토 결과. 공유가 불가하면 여기서 중단합니다.
2. 열람 범위를 확정 참여자+지휘관으로 최종 확인
3. 기본 공유 프로필 위 표로 확정
4. 작전 종료 후 데이터 폐기 확정
5. 에이전트 배포 방식: 서명 없는 수동 zip인지, 이후 자동 업데이트인지. MVP는 수동 zip으로 충분합니다.
6. 상세 페이로드 인코딩: 에이전트가 만든 compact binary로 갈지, 표시용 JSON으로 갈지. 권장은 compact binary, 웹 디코더는 얇게.

### Phase 1 — MVP

- workspace, wire 봉투, 티켓 발급·검증, `/live` 릴레이
- 에이전트: 로컬 스트림, 요약·이벤트, 공유 필터, 상세 Demand
- 웹: 요약 상황판, 한 명 드릴다운
- 로컬 mock으로 게임 없이 상황판 확인
- 기존 함대 운영 API 동작은 유지

MVP 요약 필드: 연결, 위치, 좌석/역할, 함선명, 실드/선체, hit/misl, 퀀텀/ETA, 연료, 바이탈, 다운/사망/좌석 이벤트.

### Phase 2 — 풀 커버리지

- 공유가 허용된 5.0 전 필드를 상세 채널에 포함
- presence 맵, 계약 revision 캐시, 미지 필드
- 편성표 대조, 스키마 태그 검사
- 공유 프로필 웹 설정

### Phase 3 — 고도화

- 느린 회선용 틱 2Hz 자동 전환
- 지휘관 경보 집중 보기
- 에이전트 업데이트 안내
- 필요 시에만 이벤트 타임라인 사후 요약. 원본 프레임 저장은 계속 하지 않음

---

## 7. 한 줄로 고정한 동작

대원 PC의 Rust 에이전트가 공식 텔레메트리를 읽어 걸러서 올리고, 운영 호스트의 Rust 릴레이는 서명 티켓만 확인한 뒤 최신 바이트를 작전 룸에 나눠 주며, 외부 인증 서버는 누가 그 작전에 들어올 수 있는지만 책임집니다.
