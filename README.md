# sc-fleet-telemetry

Star Citizen Alpha 5.0 공식 텔레메트리로 작전 참여자끼리 상태를 나누는 실시간 함대 브로드캐스트입니다.

이 저장소는 공개용 설계 위키와 Cargo workspace 뼈대를 담습니다. 실소켓, 티켓 검증, 팬아웃, gRPC 구독 같은 MVP 런타임은 아직 없습니다.

This project is unofficial and independent. It is neither endorsed nor supported by Roberts Space Industries or Cloud Imperium Games.

## 개요

- 대원 PC의 Rust 클라이언트는 Linux와 Windows를 동시에 지원하며, 로컬 텔레메트리를 읽고 걸러서 올립니다.
- 운영 호스트의 Rust 서버는 최신 바이트만 룸에 나눠 줍니다.
- 접속 권한은 외부 인증 서버의 HMAC-SHA256 짧은 티켓으로 확인합니다.
- 게임별 수집·스키마·정규화는 `adapters/`에만 둡니다.

## 폴더 구조

```
shared/                 서버·클라 공용 파운데이션
server/                 서버 파운데이션과 런타임
client/                 클라이언트 파운데이션과 런타임
adapters/starcitizen/   Star Citizen 5.0 어댑터
proto/starcitizen/5.0.4/ 공식 스키마 고정 복사
docs/                   설계 위키
deploy/                 리버스 프록시 공개 예시
fixtures/telemetry/     mock 재생용 캡처 자리
```

## 빠른 실행

Rust 1.83 이상이 필요합니다.

```bash
cargo check --workspace
cargo run -p server-runtime -- --health
cargo run -p client-runtime -- --mock
```

자세한 실행 방법은 [문서 위키](docs/README.md)를 보세요.

## 문서

설계, 프로토콜, 어댑터, 약관 항목은 [`docs/README.md`](docs/README.md)에서 시작합니다.

## 라이선스

애플리케이션 코드 라이선스는 아직 지정하지 않았습니다.

`proto/starcitizen/5.0.4/`의 스키마는 Cloud Imperium Games의 Star Citizen SDK `sc-5.0.4`에서 복사했습니다. 고지와 해시는 [`proto/starcitizen/5.0.4/NOTICE.md`](proto/starcitizen/5.0.4/NOTICE.md)에 있습니다.
