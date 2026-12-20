# 문서 위키

sc-fleet-telemetry의 공개 설계 문서입니다. 루트 [README](../README.md)는 저장소 소개와 빠른 실행만 다룹니다.

## 시작하기

1. [텔레메트리 설계](architecture/overview.md) — 전제, Linux·Windows 클라이언트, 구성 요소, 티켓, 보안, 로드맵
2. [스탠드얼론과 어댑터](architecture/standalone.md) — 독립 운영, 수집·앞단·인증 교체 경계, 선택 연동 예시
3. [워크스페이스](architecture/workspace.md) — workspace, 크레이트, 의존 방향, 클라이언트 빌드 타깃, 로컬 실행
4. [프로토콜](architecture/protocol.md) — 봉투, 채널, 업링크·다운링크, 드릴다운
5. [Star Citizen 수집 어댑터](adapters/starcitizen.md) — 스키마, 로컬 gRPC, Linux·Windows 연동, 수집, 정규화
6. [라이선스와 약관](compliance/license-and-tos.md) — SDK 라이선스, 이용약관, 고지
7. [Phase 0 체크리스트](planning/phase0-checklist.md) — 실측, Linux·Windows 클라이언트 확인, 구현 전 결정

## 관련 원본

- 공식 SDK 서브모듈: [`../third_party/starcitizen-sdk`](../third_party/starcitizen-sdk) (`sc-5.0.4`)
- 공식 proto: [`../third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto/`](../third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto/)
- 리버스 프록시 예시: [`../deploy/nginx-live.example.conf`](../deploy/nginx-live.example.conf)

구현은 Phase 0의 약관 결론과 LIVE 실측이 끝난 뒤에만 시작합니다.
