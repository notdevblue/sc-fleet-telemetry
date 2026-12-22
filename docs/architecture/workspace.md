# 아키텍처

[위키 홈](../README.md) · [텔레메트리 설계](overview.md) · [스탠드얼론과 어댑터](standalone.md) · [프로토콜](protocol.md) · [수집 어댑터](../adapters/starcitizen.md)

클라이언트와 서버는 같은 Rust workspace에 둡니다. 파운데이션은 `shared/`, `server/`, `client/`에 두고, 게임별 구현은 `adapters/`에만 둡니다. 파운데이션 폴더와 크레이트 이름에는 특정 게임·앱 이름을 넣지 않습니다. 이 저장소는 특정 웹·인증 서비스에 묶이지 않는 스탠드얼론이며, 수집·앞단·인증은 코어 계약 뒤에서 교체합니다. 경계는 [스탠드얼론과 어댑터](standalone.md)를 보세요.

## 디렉터리

앱 바이너리는 루트에 두지 않습니다. 파운데이션은 `shared/`, `server/`, `client/`에 두고, 게임별 구현은 `adapters/`에 격리합니다.

```
sc-fleet-telemetry/
  shared/
    types/                       shared-types. 식별자, 프레즌스
      src/identity.rs
      src/presence.rs
    error/                       shared-error. 워크스페이스 공통 Error / ErrorKind / Result
    protocol/                    shared-protocol. 프레임, 제어 메시지, 채널
      src/frame/                 header · envelope · encode · decode
      src/control/               types · encode · decode
      src/wire.rs
    auth/                        shared-auth. 티켓 클레임, 역할, 검증 계약. 발급기는 이 계약 뒤 어댑터
      src/ticket/                claims · codec · crypto
  server/
    core/                        server-core. 룸 엔진
      src/membership/            room · slot · snapshot
      src/routing.rs
      src/demand.rs
      src/lifecycle.rs
      src/delivery.rs
      src/engine/                types · state · session
    runtime/                     composition root. CLI · 설정 · wiring만
      src/main.rs
      src/cli.rs
      src/config/                ServerConfig + 런타임 기본값 SSOT
      src/bootstrap.rs
      src/listen/                server · handshake · session · hub · io · frames
  client/
    core/                        client-core. 수집·정규화·필터·전송 파이프라인
      src/collect.rs
      src/normalize.rs
      src/filter.rs
      src/transport.rs
    runtime/                     composition root. CLI · 설정 · wiring만
      src/main.rs
      src/cli.rs
      src/config.rs              ClientConfig
      src/bootstrap.rs
  adapters/
    starcitizen/                 adapter-starcitizen. SC 5.0 수집·스키마·매핑
      src/schema.rs              태그, proto 경로, 로컬 엔드포인트 SSOT
      src/collect.rs
      src/norm/                  model · filter · presence · summary
  third_party/starcitizen-sdk/   공식 SDK 서브모듈 (`sc-5.0.4`)
  fixtures/telemetry/            mock 재생용 캡처
  deploy/                        리버스 프록시 공개 예시
  docs/                          설계 위키
  Cargo.toml                     workspace 멤버·패키지 메타·의존성 SSOT
```

workspace 멤버: `shared/types`, `shared/error`, `shared/protocol`, `shared/auth`, `server/core`, `server/runtime`, `client/core`, `client/runtime`, `adapters/starcitizen`. 이후 수집 어댑터(`eve` 등)는 `adapters/` 아래에 같은 방식으로 추가합니다. 앞단·인증 발급 구현은 코어 크레이트에 넣지 않습니다.

각 크레이트 `src/` 안에서도 책임이 다른 코드를 한 폴더에 평평하게 두지 않습니다. 성질이 같은 코드는 가까이 두고, 의미 없는 미세 파일 파편화는 피합니다. 에러 타입은 `shared/error`에만 둡니다.

## 단방향 의존성

| 크레이트 | 의존해도 되는 것 | 의존하면 안 되는 것 |
|---|---|---|
| `shared-types` | 표준 라이브러리 | 다른 workspace 크레이트 |
| `shared-error` | 표준 라이브러리 | 다른 workspace 크레이트 |
| `shared-protocol` | `shared-types`, `shared-error` | `server/*`, `client/*`, `adapters/*`, `shared-auth` |
| `shared-auth` | `shared-types`, `shared-error` | `server/*`, `client/*`, `adapters/*`, `shared-protocol` |
| `server-core` | `shared-*` | `client/*`, `adapters/*`, `server-runtime` |
| `server-runtime` | `server-core`, `shared-*` | `client/*`, `adapters/*` |
| `client-core` | `shared-*` | `server/*`, `adapters/*` |
| `adapter-starcitizen` | `client-core`, `shared-*` | `server/*` |
| `client-runtime` | `client-core`, `shared-*`, `adapter-starcitizen` | `server/*` |

- `shared/*`는 `server/*`, `client/*`, `adapters/*`를 의존하지 않습니다.
- `server/*`는 `shared/*`만 의존합니다.
- `client-core`는 `shared/*`만 의존합니다. 게임 스키마와 수집 구현은 어댑터에 둡니다.
- `adapter-starcitizen`은 파운데이션만 참조합니다. 서버 크레이트를 의존하지 않습니다.
- `server-runtime`은 proto 디코더와 정규화 크레이트를 넣지 않습니다. 그래야 서버가 페이로드를 깊게 열 수 없습니다.
- `client-runtime`은 `client-core`, `shared-*`, `adapter-starcitizen`을 조립하는 composition root입니다.
- 앞단은 proto를 모릅니다. 클라이언트가 만든 요약/상세 바이트를 표시 모델로만 읽습니다. 권장: 클라이언트가 요약·상세 모두 표시용 바이너리(또는 compact JSON)로 올리고, 서버는 바이트만 전달합니다. 앞단 번들에 proto 런타임을 넣지 않습니다.
- 서버는 `shared-auth` 검증 계약만 봅니다. 로컬/룸 토큰 발급기와 외부 발급기는 그 계약 뒤에서 교체합니다.

## 단일 관리 지점

| 항목 | 유일한 정의 위치 |
|---|---|
| workspace 멤버, 패키지 버전/edition/license, 크레이트 path | 루트 `Cargo.toml` |
| 하위 패키지 메타데이터와 내부 의존성 | 각 `Cargo.toml`의 `.workspace = true` |
| 슬롯/룸 식별자, 프레즌스 | `shared-types` |
| 워크스페이스 공통 에러 (`Error`, `ErrorKind`, `Result`) | `shared-error` |
| 프로토콜 버전, 매직 바이트, 채널/종류/플래그, 페이로드 상한, 수요 메시지, 라이브 WebSocket 경로 | `shared-protocol` |
| 티켓 버전·TTL, 클레임, 역할, 검증 계약, unix 시계 (`unix_now_secs`) | `shared-auth` |
| 스키마 태그, protobuf 패키지, 공식 로컬 엔드포인트 | `adapters/starcitizen` |
| 서버 bind, 틱, 타임아웃, 룸/멤버/연결 상한, 세션 read timeout, accept poll, env 키 | `server/runtime/src/config/defaults.rs` + `ServerConfig` |
| 클라이언트 mock/endpoint 바인딩 | `client/runtime/src/config.rs` (`ClientConfig`) |

런타임 값은 앱과 여러 모듈에 흩뿌리지 않습니다. 페이로드 상한, 채널, 종류, 슬롯, 티켓처럼 서버와 클라가 같이 쓰는 값은 `shared/*`에만 둡니다.

공식 crate를 git 의존할 수도 있지만, 운영 빌드 재현을 위해 공식 SDK를 `third_party/starcitizen-sdk` 서브모듈로 `sc-5.0.4`에 고정합니다. `.proto`는 `third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto/`에 있습니다. 클론 시 `git clone --recurse-submodules` 또는 `git submodule update --init --recursive`가 필요합니다.

현재 트리는 뼈대입니다. 스키마 코드 생성, 소켓 런타임, 티켓 검증 구현은 이후 Phase에서 붙입니다.

## 클라이언트 빌드 타깃과 OS 경계

클라이언트(`client-core`, `client-runtime`, `adapter-starcitizen`)의 목표 빌드 타깃은 다음 두 가지입니다.

| 타깃 | OS |
|---|---|
| `x86_64-unknown-linux-gnu` | Linux |
| `x86_64-pc-windows-msvc` | Windows |

- 두 타깃을 같은 소스에서 빌드합니다. 클라이언트 크레이트와 소스 트리는 공용으로 유지합니다.
- `client/core`와 `client/runtime`에서 OS 종속 API를 직접 하드코딩하지 않습니다. 파이프라인·CLI·설정 조립 코드는 표준 라이브러리와 공용 크레이트만 사용합니다.
- OS 차이는 설정 경로, 종료 시그널, 실행 파일 패키징 경계로만 격리합니다. 네트워크·gRPC·WebSocket 핵심 코어는 공용으로 유지합니다.
- `adapter-starcitizen`의 로컬 엔드포인트와 스키마 상수도 OS와 무관합니다. Linux·Windows 전제는 [수집 어댑터](../adapters/starcitizen.md)를 보세요.

## 코어가 노출하는 접점

코어는 특정 웹이나 인증 제품을 모릅니다. 앞단과 인증 어댑터는 아래 계약만 사용합니다.

- 와이어: `/live` WebSocket, [프로토콜](protocol.md)의 봉투·구독 이벤트
- 인증: `shared/auth` 티켓 클레임과 검증. 발급은 로컬/룸 토큰 또는 외부 서비스
- 수집: `client-core` 수집 계약. 게임·소스 구현은 `adapters/`

기존 웹에 붙일 때의 선택 접점 예시:

- 작전 실시간 상황판
- 작전 상세·지휘관 화면에서 진입 링크
- 설정 또는 상황판의 클라이언트 연결

독립 웹 뷰어나 Rust TUI/GUI/오버레이도 같은 와이어·티켓 계약으로 붙입니다. 참여·편성·준비 확인 같은 기존 작전 API가 있어도 코어는 그 API를 호출하지 않습니다.

## 로컬 실행

Linux와 Windows에서 같은 명령을 씁니다.

```text
git submodule update --init --recursive
cargo check --workspace
cargo run -p server-runtime -- --health
cargo run -p client-runtime -- --mock
cargo run -p client-runtime -- --endpoint 127.0.0.1:2942
```

목표 클라이언트 릴리스 빌드:

```text
cargo build -p client-runtime --release --target x86_64-unknown-linux-gnu
cargo build -p client-runtime --release --target x86_64-pc-windows-msvc
```

대원 배포물은 OS별 `client-runtime` 릴리스 바이너리입니다. Linux는 실행 파일, Windows는 `.exe`로 패키징합니다. 운영 호스트에는 서버 바이너리만 올립니다.

로컬에서 앞단을 붙일 때는 서버와 mock 퍼블리셔를 같은 와이어로 기동합니다. 게임이 없어도 상황판을 볼 수 있게 하는 것이 목표입니다. 외부 웹 없이 스탠드얼론으로 확인하는 것이 기본입니다.

리버스 프록시에서 `/live`를 서버로 넘기는 공개 예시는 [`../../deploy/nginx-live.example.conf`](../../deploy/nginx-live.example.conf)에 있습니다.

[위키 홈](../README.md)
