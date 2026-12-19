# 어댑터

[위키 홈](../README.md) · [워크스페이스](../architecture/workspace.md) · [프로토콜](../architecture/protocol.md) · [라이선스와 약관](../compliance/license-and-tos.md)

게임·소스별 도메인 구현은 `adapters/`에만 둡니다. 파운데이션 크레이트는 어댑터를 모릅니다. 현재 어댑터는 Star Citizen 5.0 하나입니다.

## `adapter-starcitizen`

| 경로 | 역할 |
|---|---|
| `adapters/starcitizen/src/schema/` | 스키마 태그, protobuf 패키지, 로컬 엔드포인트, SDK proto 경로 |
| `adapters/starcitizen/src/collect/` | 로컬 수집기. `client-core`의 `Collector`를 구현 |
| `adapters/starcitizen/src/norm/` | presence, 공유 필터, 요약 투영, 이벤트 추출 |

의존: `client-core`, `shared-*`. 서버 크레이트는 의존하지 않습니다.

## 공식 스키마

공식 SDK `sc-5.0.4` 기준입니다.

- 로컬 gRPC `127.0.0.1:2942`, 평문, 기본 20Hz, `authorization: Bearer <passphrase>`
- 스키마 패키지 `sc.game.telemetry.v1`
- `TriggerGameAction`은 게임 옵션 Actions가 켜져 있을 때만 동작합니다

스키마 원본과 고지는 공식 SDK 서브모듈 [`../../third_party/starcitizen-sdk`](../../third_party/starcitizen-sdk)의 `sc-5.0.4`에 있습니다. `.proto` 경로는 `third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto/sc/game/telemetry/v1/`입니다. 운영 빌드 재현을 위해 서브모듈 커밋을 고정합니다.

스키마 태그, 로컬 엔드포인트, proto 경로의 코드 SSOT는 `adapters/starcitizen` 한 곳입니다.

## 클라이언트 파이프라인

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

서버는 이 의미를 해석하지 않습니다. 자세한 채널 규칙은 [프로토콜](../architecture/protocol.md)을 보세요.

[위키 홈](../README.md)
