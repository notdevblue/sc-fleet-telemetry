# sc-fleet-telemetry

Star Citizen Alpha 5.0 공식 텔레메트리로 작전 참여자끼리 상태를 나누는 **실시간 함대 브로드캐스트**입니다.

- 외부 릴레이·TURN·Workers 없이 운영 호스트 안에서 자체 호스팅합니다.
- 대원 IP를 서로에게 보여 주지 않습니다. P2P·홀펀칭은 쓰지 않습니다.
- 대원 PC의 **초경량 Rust 에이전트**가 로컬 텔레메트리를 읽고 걸러서 올리고, 운영 호스트의 **초경량 Rust 덤프 릴레이**가 최신 바이트만 룸에 나눠 줍니다.
- 접속 권한은 **외부 인증 서버(HMAC-SHA256 짧은 티켓 발급기)** 가 확인하고, 릴레이는 서명·만료·클레임만 검증합니다.

이 저장소는 현재 **공개용 최종 설계서와 Cargo workspace 뼈대**만 포함합니다. MVP 런타임(실소켓, 티켓 검증, 팬아웃, gRPC 구독)은 아직 구현하지 않았습니다.

This project is unofficial and independent. It is neither endorsed nor supported by Roberts Space Industries or Cloud Imperium Games.

## 아키텍처 요약

```
[대원 PC]
  Star Citizen 5.0  --gRPC-->  client/agent
                                 | client/sc-telemetry-* 정규화 · presence · 공유 필터
                                 | shared/relay-wire 업링크
                                 v
[운영 호스트]
  리버스 프록시  /live  -->  server/relay
  외부 인증 서버         -->  HMAC-SHA256 짧은 티켓 발급
  server/relay           -->  shared/relay-wire + server/relay-core

[대원 브라우저]
  인증 서버에서 티켓 수령  -->  WSS /live 구독
```

역할 분리:

| 구성 | 하는 일 | 하지 않는 일 |
|---|---|---|
| 외부 인증 서버 | 로그인, 작전 권한, 짧은 티켓 발급 | 20Hz 수신, 팬아웃, 프레임 저장 |
| `client/agent` | CLI, 설정, 클라 크레이트와 공용 와이어 조립 | 서버에 게임 passphrase 전송, 게임 액션 호출 |
| `server/relay` | CLI, 설정, 서버 엔진과 공용 와이어 조립 | 텔레메트리 의미 해석, DB 읽기/쓰기, 클라 크레이트 의존 |
| 웹 | 티켓 요청, 상황판 렌더 | 다른 대원 PC에 직접 접속 |

자세한 공개 설계는 [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), LIVE 실측·약관 항목은 [`docs/PHASE0_CHECKLIST.md`](docs/PHASE0_CHECKLIST.md)를 보세요.

구현은 Phase 0의 약관 결론과 실측이 끝난 뒤에만 시작합니다. SDK 라이선스와 `SCHEMAS.md`는 텔레메트리를 기기 안에 두고, 플레이어 간 수집·집계는 게임 이용약관의 적용을 받는다고 적습니다.

## 워크스페이스 구조

```
sc-fleet-telemetry/
  server/
    relay/                      릴레이 composition root (CLI · 설정 · wiring)
      src/cli/
      src/config/
      src/bootstrap/
      Dockerfile
    relay-core/                 서버 전용 룸 엔진
      src/membership/
      src/delivery/
      src/demand/
      src/lifecycle/
      src/engine/
  client/
    agent/                      에이전트 composition root (CLI · 설정 · wiring)
      src/cli/
      src/config/
      src/bootstrap/
    sc-telemetry-schema/        proto/sc-5.0.4 스키마 경계
      src/identity/
      src/source/
      src/local/
    sc-telemetry-norm/          SC 5.0 클라 전용 정규화
      src/model/
      src/presence/
      src/filter/
      src/summary/
      src/event/
  shared/
    relay-wire/                 서버·클라 공용 봉투 · 제어 메시지 · 티켓 계약
      src/identity/
      src/frame/
      src/control/
      src/ticket/
  proto/sc-5.0.4/               공식 api.proto · types.proto 고정 복사 + 라이선스 고지
  docs/                         공개 설계서와 Phase 0 체크리스트
  deploy/                       Compose · Nginx 공개 예시
  fixtures/telemetry/           mock 재생용 캡처 자리
  Cargo.toml                    workspace 루트. 멤버·버전·의존성 SSOT
```

단방향 의존성:

- `shared/*`는 표준 라이브러리만 의존합니다. `server/*`, `client/*`를 의존하지 않습니다.
- `server/*`는 `shared/*`만 의존합니다. `client/*`를 의존하지 않습니다.
- `client/*`는 `shared/*`만 의존합니다. `server/*`를 의존하지 않습니다.
- 서버 전용 엔진은 `server/relay-core`에 두고, 슬롯·룸·프레즌스·수요 타입은 `shared/relay-wire`를 단일 관리 지점으로 씁니다.

## 빌드와 체크

Rust 1.83 이상이 필요합니다.

```bash
cargo check --workspace
cargo build --workspace
cargo run -p sc-fleet-relay -- --help
cargo run -p sc-fleet-relay -- --health
cargo run -p sc-fleet-agent -- --help
cargo run -p sc-fleet-agent -- --mock
cargo run -p sc-fleet-agent -- --endpoint 127.0.0.1:2942
```

공개 배포 예시는 값을 채운 뒤 사용합니다.

```bash
# deploy/docker-compose.example.yml
# deploy/nginx-live.example.conf
# server/relay/Dockerfile
```

`LIVE_TICKET_SECRET` 같은 비밀값은 `.env`에만 두고 커밋하지 않습니다. 에이전트 배포물에도 넣지 않습니다.

## 라이선스와 고지

이 저장소의 애플리케이션 코드 라이선스는 아직 지정하지 않았습니다.

`proto/sc-5.0.4/`의 스키마 파일은 Cloud Imperium Games의 Star Citizen SDK `sc-5.0.4`에서 복사했습니다. 해당 파일은 Star Citizen Developer Terms and Licence의 적용을 받습니다. 출처와 해시는 [`proto/sc-5.0.4/NOTICE.md`](proto/sc-5.0.4/NOTICE.md)에 있습니다.
