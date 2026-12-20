# 수집 어댑터

[위키 홈](../README.md) · [워크스페이스](../architecture/workspace.md) · [스탠드얼론과 어댑터](../architecture/standalone.md) · [프로토콜](../architecture/protocol.md) · [라이선스와 약관](../compliance/license-and-tos.md)

이 문서는 **수집(입력) 어댑터**를 다룹니다. 게임·소스별 도메인 구현은 `adapters/`에만 둡니다. 파운데이션 크레이트는 수집 어댑터를 모릅니다. 현재 수집 어댑터는 Star Citizen 5.0 하나이며, 이후 `eve` 등 다른 소스도 같은 자리에 격리합니다.

앞단 UI/뷰어와 인증(티켓 발급)은 수집 어댑터와 별개입니다. 코어가 노출하는 와이어·구독·`shared/auth` 검증 계약 뒤에서 교체합니다. 전체 경계는 [스탠드얼론과 어댑터](../architecture/standalone.md)를 보세요.

## `adapter-starcitizen`

| 경로 | 역할 |
|---|---|
| `adapters/starcitizen/src/schema.rs` | 스키마 태그, protobuf 패키지, 로컬 엔드포인트, SDK proto 경로 |
| `adapters/starcitizen/src/collect.rs` | 로컬 수집기. `client-core`의 `Collector`를 구현 |
| `adapters/starcitizen/src/norm/` | presence, 공유 필터, 요약 투영, 이벤트 추출 |

의존: `client-core`, `shared-*`. 서버 크레이트는 의존하지 않습니다.

## 공식 스키마

공식 SDK `sc-5.0.4` 기준입니다.

- 로컬 gRPC `127.0.0.1:2942`, 평문, 기본 20Hz, `authorization: Bearer <passphrase>`
- 스키마 패키지 `sc.game.telemetry.v1`
- `TriggerGameAction`은 게임 옵션 Actions가 켜져 있을 때만 동작합니다

스키마 원본과 고지는 공식 SDK 서브모듈 [`../../third_party/starcitizen-sdk`](../../third_party/starcitizen-sdk)의 `sc-5.0.4`에 있습니다. `.proto` 경로는 `third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto/sc/game/telemetry/v1/`입니다. 운영 빌드 재현을 위해 서브모듈 커밋을 고정합니다.

스키마 태그, 로컬 엔드포인트, proto 경로의 코드 SSOT는 `adapters/starcitizen` 한 곳입니다.

## 로컬 gRPC와 지원 OS

Star Citizen 5.0 로컬 gRPC(`127.0.0.1:2942`) 연동은 Windows 네이티브 실행과 Linux(Proton/Wine 포함) 환경 모두에서 동작해야 합니다. `client-runtime`과 `adapter-starcitizen`은 두 환경에서 같은 엔드포인트·같은 인증 헤더·같은 스트림 계약을 씁니다.

전제:

- 게임 프로세스가 연 로컬 서비스는 대원 PC의 `127.0.0.1:2942`로 보입니다. 클라이언트는 원격 호스트나 다른 기기의 텔레메트리 포트에 붙지 않습니다.
- Windows에서는 게임과 클라이언트가 같은 OS에서 네이티브로 실행됩니다.
- Linux에서는 게임이 Proton 또는 Wine으로 실행될 수 있습니다. 클라이언트는 Linux 네이티브 바이너리로 두고, 루프백으로 같은 포트에 접속합니다.
- 평문 gRPC, Bearer passphrase, Local Only, Actions 비활성 안내는 OS와 무관합니다.

확인 포인트:

- Windows 네이티브에서 Game Telemetry를 켠 뒤 `127.0.0.1:2942`에 클라이언트가 붙는가
- Linux에서 Proton 또는 Wine으로 게임을 실행한 뒤, Linux 네이티브 클라이언트가 같은 주소에 붙는가
- Proton/Wine 환경에서 루프백이 호스트 `127.0.0.1`로 전달되는가. 게임 프리픽스 안에서만 포트가 열리면 실패로 기록합니다
- Game Telemetry Off, passphrase 오류, Local Only가 두 OS에서 같은 실패로 보이는가
- 공식 Telemetry Viewer와 클라이언트를 동시에 붙이는 동작이 OS마다 달라지지 않는가
- 클라이언트 실행·정상 종료·강제 종료 뒤 로컬 소켓과 프로세스가 정리되는가

실측 항목은 [Phase 0 체크리스트](../planning/phase0-checklist.md)에 있습니다. 지원 OS와 크로스플랫폼 원칙은 [텔레메트리 설계](../architecture/overview.md)를 보세요. 수집 어댑터를 바꿔도 앞단·인증 계약은 그대로입니다.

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
