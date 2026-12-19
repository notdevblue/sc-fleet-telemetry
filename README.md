# sc-fleet-telemetry

Star Citizen Alpha 5.0 공식 텔레메트리로 작전 참여자끼리 상태를 나누는 **실시간 함대 브로드캐스트**입니다.

- 외부 릴레이·TURN·Workers 없이 운영 호스트 안에서 자체 호스팅합니다.
- 대원 IP를 서로에게 보여 주지 않습니다. P2P·홀펀칭은 쓰지 않습니다.
- 대원 PC의 **초경량 Rust 클라이언트**가 로컬 텔레메트리를 읽고 걸러서 올리고, 운영 호스트의 **초경량 Rust 덤프 서버**가 최신 바이트만 룸에 나눠 줍니다.
- 접속 권한은 **외부 인증 서버(HMAC-SHA256 짧은 티켓 발급기)** 가 확인하고, 서버는 서명·만료·클레임만 검증합니다.

이 저장소는 현재 **공개용 최종 설계서와 Cargo workspace 뼈대**만 포함합니다. MVP 런타임(실소켓, 티켓 검증, 팬아웃, gRPC 구독)은 아직 구현하지 않았습니다.

This project is unofficial and independent. It is neither endorsed nor supported by Roberts Space Industries or Cloud Imperium Games.

## 아키텍처 요약

```
[대원 PC]
  Star Citizen 5.0  --gRPC-->  client/runtime
                                 | adapters/starcitizen 수집 · 정규화 · 공유 필터
                                 | client/core 파이프라인
                                 | shared/protocol 업링크
                                 v
[운영 호스트]
  리버스 프록시  /live  -->  server/runtime
  외부 인증 서버         -->  HMAC-SHA256 짧은 티켓 발급
  server/runtime         -->  server/core + shared/*

[대원 브라우저]
  인증 서버에서 티켓 수령  -->  WSS /live 구독
```

역할 분리:

| 구성 | 하는 일 | 하지 않는 일 |
|---|---|---|
| 외부 인증 서버 | 로그인, 작전 권한, 짧은 티켓 발급 | 20Hz 수신, 팬아웃, 프레임 저장 |
| `client/runtime` | CLI, 설정, 클라 파운데이션과 어댑터 조립 | 서버에 게임 passphrase 전송, 게임 액션 호출 |
| `server/runtime` | CLI, 설정, 서버 엔진과 공용 크레이트 조립 | 텔레메트리 의미 해석, DB 읽기/쓰기, 클라·어댑터 의존 |
| `adapters/starcitizen` | SC 5.0 스키마, 수집, 정규화 | 서버 엔진, 전송 런타임 소유 |
| 웹 | 티켓 요청, 상황판 렌더 | 다른 대원 PC에 직접 접속 |

자세한 공개 설계는 [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), LIVE 실측·약관 항목은 [`docs/PHASE0_CHECKLIST.md`](docs/PHASE0_CHECKLIST.md)를 보세요.

구현은 Phase 0의 약관 결론과 실측이 끝난 뒤에만 시작합니다. SDK 라이선스와 `SCHEMAS.md`는 텔레메트리를 기기 안에 두고, 플레이어 간 수집·집계는 게임 이용약관의 적용을 받는다고 적습니다.

## 워크스페이스 구조

파운데이션 레이어(`shared/`, `server/`, `client/`)의 폴더와 크레이트 이름은 게임·앱에 묶이지 않습니다. 게임별 구현은 `adapters/`에만 둡니다.

```
sc-fleet-telemetry/
  shared/
    types/                      shared-types. 공용 식별자·상태
    protocol/                   shared-protocol. 프레임·제어 메시지·채널
    auth/                       shared-auth. 티켓·클레임·검증 계약
  server/
    core/                       server-core. 룸·멤버십·구독·라우팅·생명주기
    runtime/                    server-runtime. CLI · 설정 · wiring
      src/cli/
      src/config/
      src/bootstrap/
      Dockerfile
  client/
    core/                       client-core. 수집·정규화·필터·전송 파이프라인
    runtime/                    client-runtime. CLI · 설정 · wiring
      src/cli/
      src/config/
      src/bootstrap/
  adapters/
    starcitizen/                adapter-starcitizen. SC 5.0 수집·스키마·매핑
      src/schema/
      src/collect/
      src/norm/
  proto/starcitizen/5.0.4/      공식 api.proto · types.proto 고정 복사 + 라이선스 고지
  docs/                         공개 설계서와 Phase 0 체크리스트
  deploy/                       Compose · Nginx 공개 예시
  fixtures/telemetry/           mock 재생용 캡처 자리
  Cargo.toml                    workspace 루트. 멤버·버전·의존성 SSOT
```

단방향 의존성:

- `shared-types`는 표준 라이브러리만 의존합니다.
- `shared-protocol`과 `shared-auth`는 `shared-types`만 의존합니다.
- `server-core`와 `server-runtime`은 `shared-*`만 의존합니다. `client/*`, `adapters/*`를 의존하지 않습니다.
- `client-core`는 `shared-*`만 의존합니다. `server/*`, `adapters/*`를 의존하지 않습니다.
- `adapter-starcitizen`은 `client-core`와 `shared-*`만 의존합니다. `server/*`를 의존하지 않습니다.
- `client-runtime`은 `client-core`, `shared-*`, `adapter-starcitizen`을 조립합니다.

## 빌드와 체크

Rust 1.83 이상이 필요합니다.

```bash
cargo check --workspace
cargo build --workspace
cargo run -p server-runtime -- --help
cargo run -p server-runtime -- --health
cargo run -p client-runtime -- --help
cargo run -p client-runtime -- --mock
cargo run -p client-runtime -- --endpoint 127.0.0.1:2942
```

공개 배포 예시는 값을 채운 뒤 사용합니다.

```bash
# deploy/docker-compose.example.yml
# deploy/nginx-live.example.conf
# server/runtime/Dockerfile
```

`LIVE_TICKET_SECRET` 같은 비밀값은 `.env`에만 두고 커밋하지 않습니다. 클라이언트 배포물에도 넣지 않습니다.

## 라이선스와 고지

이 저장소의 애플리케이션 코드 라이선스는 아직 지정하지 않았습니다.

`proto/starcitizen/5.0.4/`의 스키마 파일은 Cloud Imperium Games의 Star Citizen SDK `sc-5.0.4`에서 복사했습니다. 해당 파일은 Star Citizen Developer Terms and Licence의 적용을 받습니다. 출처와 해시는 [`proto/starcitizen/5.0.4/NOTICE.md`](proto/starcitizen/5.0.4/NOTICE.md)에 있습니다.
