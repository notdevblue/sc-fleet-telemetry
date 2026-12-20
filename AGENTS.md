# 개발 지침

이 문서는 `sc-fleet-telemetry`에서 코드를 바꿀 때 지키는 규칙입니다. 상세 설계는 [`docs/README.md`](docs/README.md)를 봅니다.

## 1. 파운데이션 구조와 네이밍

- 이 프로젝트는 `auth-shark`나 특정 웹 서비스에 종속되지 않는 완전 독립 스탠드얼론입니다. 입력(수집), 출력(앞단 UI/뷰어), 인증(티켓 발급·검증)은 모두 어댑터 교체형으로 유지하고, 특정 웹·서비스에 코어를 묶지 않습니다.
- `shared/`, `server/`, `client/`는 특정 게임이나 애플리케이션에 종속되지 않는 도메인 중립 파운데이션입니다.
- 파운데이션 폴더와 크레이트 이름에 `relay`, `sc-telemetry` 같은 앱·게임 특화 이름을 쓰지 않습니다.
- 게임·소스별 수집 구현은 전부 `adapters/` 아래에 격리합니다. 예: `adapters/starcitizen/`. 앞단과 인증 발급은 코어가 노출하는 와이어 프로토콜·구독 이벤트·`shared/auth` 검증 계약 뒤에서 교체합니다.

단방향 의존성:

| 크레이트 | 의존해도 되는 것 |
|---|---|
| `shared-types`, `shared-error` | 표준 라이브러리만 |
| `shared-protocol`, `shared-auth` | `shared-types`, `shared-error` |
| `server/*` | `shared/*`만. `server-runtime`은 조립을 위해 `server-core`도 참조 |
| `client/core` | `shared/*`만 |
| `adapters/*` | `client/core`와 `shared/*` |
| `client/runtime` | `client/core`, `shared/*`, `adapters/*`. 어댑터를 조립하는 유일한 크레이트 |

- `shared/*`는 `server/*`, `client/*`, `adapters/*`를 의존하지 않습니다.
- `client/core`는 어댑터를 의존하지 않습니다. 게임 스키마와 수집 구현은 `adapters/*`에 둡니다.
- 서버 크레이트는 어댑터와 클라이언트 크레이트를 의존하지 않습니다.

## 2. 모듈·파일 작성 원칙

- `mod.rs`에는 모듈 선언(`mod ...;`)과 공개 재수출(`pub use ...;`)만 둡니다. 구현 로직이나 큰 타입 정의를 `mod.rs`에 넣지 않습니다.
- 관련 없는 코드를 같은 폴더나 같은 파일에 섞지 않습니다. 서로 다른 관심사만 경계를 나눕니다.
- 의미 없이 폴더나 파일을 10~30줄짜리로 과도하게 조각내지 않습니다. 성질이 같은 코드는 가까이 묶습니다.
- 에러 처리는 `shared/error` 한곳에서 관리합니다. 모듈마다 `error.rs`나 별도 에러 enum을 남발하지 않고, 나머지 크레이트는 `shared_error::{Error, ErrorKind, Result}`만 사용합니다. 와이어 규격 값인 프로토콜 `ErrorCode`는 유지합니다.
- 하드코딩을 피하고 Single Source of Truth(SSOT)를 유지합니다.
  - 패키지 메타데이터와 내부 의존성은 루트 `Cargo.toml`의 `[workspace.package]`, `[workspace.dependencies]`를 `.workspace = true`로 참조합니다.
  - 프로토콜 상수는 `shared/protocol`에만 둡니다.
  - 런타임 설정은 `Config`(`ServerConfig`, `ClientConfig`)에서만 읽습니다.

## 3. 크로스플랫폼·외부 의존성·인프라

- 클라이언트(`client/*`, `adapters/*`)는 Linux와 Windows를 모두 지원합니다.
- OS 종속 API를 코어 로직에 하드코딩하지 않습니다. OS 차이는 설정 경로, 종료 시그널, 패키징 경계로만 격리합니다.
- 외부 SDK(예: Star Citizen SDK)는 직접 복사(벤더링)하지 않고 `third_party/` Git submodule로 관리합니다.
- Docker 파일(`Dockerfile`, `docker-compose*`)은 명시적 요청이 있기 전까지 추가하지 않습니다.

## 4. 문서 구조

- 루트 `README.md`는 일반 Git 프로젝트 소개, 폴더 요약, 빠른 실행, 문서 위키 링크만 유지합니다. 상세 설계는 넣지 않습니다.
- 설계·기술 문서는 `docs/`에 둡니다. 색인은 `docs/README.md`이고, 주제별 하위 폴더(`architecture/`, `adapters/`, `compliance/`, `planning/` 등)로 관리합니다.
- `docs/` 루트에 수평으로 파일을 나열하지 않습니다.

## 5. PR과 테스트

- PR은 리뷰하기 편한 작은 단위로 쪼개서 올립니다. 여러 레이어 변경을 한 번에 크게 묶지 않습니다.
- 테스트 코드는 별도 테스트 지침이 정해지기 전까지 작성하지 않습니다.
