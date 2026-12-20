# 라이선스와 약관

[위키 홈](../README.md) · [수집 어댑터](../adapters/starcitizen.md) · [Phase 0 체크리스트](../planning/phase0-checklist.md)

이 저장소의 애플리케이션 코드 라이선스는 아직 지정하지 않았습니다.

## SDK 스키마

공식 스키마는 Cloud Imperium Games의 Star Citizen SDK 서브모듈 `third_party/starcitizen-sdk`를 `sc-5.0.4`에 고정해 사용합니다. 해당 파일은 Star Citizen Developer Terms and Licence의 적용을 받습니다.

- 라이선스 사본: [`../../third_party/starcitizen-sdk/LICENSE`](../../third_party/starcitizen-sdk/LICENSE)
- 저작권 고지: [`../../third_party/starcitizen-sdk/NOTICE`](../../third_party/starcitizen-sdk/NOTICE)
- 스키마 안내: [`../../third_party/starcitizen-sdk/SCHEMAS.md`](../../third_party/starcitizen-sdk/SCHEMAS.md)
- SDK 버전: [`../../third_party/starcitizen-sdk/SDK_VERSION.md`](../../third_party/starcitizen-sdk/SDK_VERSION.md)
- `.proto` 원본: [`../../third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto/`](../../third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto/)

SDK 라이선스 제5조와 `SCHEMAS.md`는 텔레메트리를 기기 안에 두고, 플레이어 간 수집·집계는 게임 이용약관의 적용을 받는다고 적습니다. 이번 시스템은 작전 참여자끼리 상태를 공유하므로, 구현 전에 약관 검토가 Phase 0의 선행 조건입니다.

동의·최소 공유 설계는 약관 검토를 통과한다는 보장이 아닙니다. 공유가 불가하면 구현을 시작하지 않습니다.

This project is unofficial and independent. It is neither endorsed nor supported by Roberts Space Industries or Cloud Imperium Games.

검토 항목은 [Phase 0 체크리스트](../planning/phase0-checklist.md)에 있습니다.

[위키 홈](../README.md)
