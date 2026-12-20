# 프로토콜

[위키 홈](../README.md) · [워크스페이스](workspace.md) · [텔레메트리 설계](overview.md) · [스탠드얼론과 어댑터](standalone.md) · [수집 어댑터](../adapters/starcitizen.md)

이 프로토콜이 앞단 어댑터가 소비하는 표준 계약입니다. 웹, 독립 뷰어, TUI/GUI/오버레이는 아래 봉투와 구독 이벤트만 읽고, 서버·클라이언트 코어는 앞단 구현을 모릅니다. 방향 표의 `W`는 앞단 뷰어를 뜻합니다.

전송은 WebSocket binary입니다. 텍스트 JSON은 쓰지 않습니다. 서버가 여는 것은 바깥 봉투 헤더뿐이고, 안쪽 페이로드는 복사만 합니다. 코드 SSOT는 `shared-protocol`과 `shared-types`입니다.

## 공통 봉투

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
...     n     payload      서버는 불투명 바이트
```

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

- 한 WebSocket 메시지 = 봉투 하나
- 최대 페이로드: 요약 2KiB, 이벤트 1KiB, 상세 16KiB, 스냅샷 256KiB. 초과 시 해당 연결 종료
- 서버는 `magic/ver/kind/channel/payloadLen/crc`만 검사합니다. 요약 안의 실드 값 같은 필드는 읽지 않습니다.
- `flags.privacyApplied`는 클라이언트가 공유 필터를 적용했다는 표시입니다. 서버는 이 비트가 없는 `pub` 프레임을 거절합니다. 필터의 내용 자체는 클라이언트 책임입니다. 공유 프로필 변경은 선택한 인증·앞단 어댑터가 보관하고, 클라이언트가 다음 키프레임부터 적용합니다.

Hello 페이로드(클라이언트가 작성, 서버가 이 메시지만 해석):

```
ticket bytes
clientKind     1=publisher 2=viewer
schemaTag      "sc-5.0.4"
clientVersion
operationId    티켓 oid와 일치해야 함
```

Hello 성공 시 서버가 `memberSlot`을 부여합니다. 이후 업링크는 슬롯으로 식별합니다. 콜사인·memberId는 스냅샷의 룸 메타에만 넣고, 매 틱마다 반복하지 않습니다.

## 클라이언트 → 서버 업링크

클라이언트 내부 파이프라인은 [수집 어댑터](../adapters/starcitizen.md)에 있습니다.

| 채널 | 내용 | 주기 | 키프레임 |
|---|---|---|---|
| summary | 상황판 요약에 필요한 투영값만 | 변경 시, 최대 4Hz | 5초마다 또는 재접속 직후 전체 요약 |
| event | spawn/dead/downed/respawn/seat + 경보 상승(hit/misl) | 발생 즉시, 최대 20/s | 해당 없음. 유실 방지를 위해 seq 필수 |
| detail | 공유가 허용된 5.0 전 필드 + presence | 수요가 있을 때만 최대 8Hz | 구독 시작 시 전체 상세 1회 |
| ctrl | heartbeat, demand ack | 5초 heartbeat | — |

요약 페이로드에 넣는 항목(클라이언트가 이미 필터한 값):

- 연결·게임 상태, locomotion, seat, crew role, operator mode
- 위치 계층 말단, armistice
- 함선 이름/클래스, master mode, landed
- shield level/faces, hull, annunciator hit/misl
- quantum state, destination, eta
- hydrogen/quantum fuel, 전원 이상 비트
- health/oxygen 비율
- 마지막 event seq

상세 페이로드는 드릴다운용 전 필드입니다. `force_feedback`는 기본 제외입니다. Debug는 공유 프로필이 켜진 경우만 넣습니다.

하트비트: 5초. 서버는 15초 무수신이면 `stale`, 30초면 연결 종료 후 슬롯을 `disconnected`로 표시합니다. 마지막 요약 버퍼는 유지하고 값에 stale 플래그만 올립니다. 0으로 지우지 않습니다.

시퀀스는 채널마다 따로 증가합니다. 같은 seq 재전송은 서버가 버립니다. 이벤트 seq 공백이 보이면 앞단은 “일부 이벤트 누락 가능”만 표시하고, 클라이언트는 재접속 후 최근 이벤트 링(최대 32개)을 키프레임에 포함합니다.

## 서버 → 앞단 다운링크

접속 직후:

1. `RoomSnapshot`: 룸 메타(작전 id, 틱 Hz, 멤버 슬롯↔콜사인↔역할) + 각 슬롯의 최신 summary 바이트 + 최근 이벤트 링 + presence
2. 이후 `RoomTick` 2~4Hz. 기본 4Hz
3. 이벤트는 틱을 기다리지 않고 `RoomEvent`로 즉시
4. 상세 구독 중인 앞단에만 `DetailFrame` 최대 8Hz

`RoomTick` 구성:

```
tickSeq
serverTimeMs
changedCount
repeat:
  memberSlot
  flags          live/stale/disconnected/privacy
  summaryLen
  summaryBytes   클라이언트가 올린 최신 요약 그대로
```

변경이 없는 슬롯은 틱에서 빼도 됩니다. 앞단은 마지막 값을 유지합니다. 2초마다 한 번은 전체 슬롯을 넣어 신규 상태와 어긋남을 막습니다.

앞단은 요약 바이트를 해석해 카드를 그립니다. 서버는 카드 의미를 모릅니다.

Presence 메시지: 슬롯의 live/stale/disconnected/left. 참여 취소로 Kick되면 `left`.

## 드릴다운 온디맨드

아무도 대원 X의 상세를 보지 않으면, X의 클라이언트는 상세 스트림을 올리지 않습니다. 서버가 실수로 받아도 버립니다.

```
앞단              서버                       클라이언트 X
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

- 구독은 앞단 연결당 동시에 1명만. 다른 대원을 누르면 이전 구독을 자동 해제합니다.
- 같은 대원을 여러 앞단이 보면 refcount만 증가합니다. 클라이언트는 한 번만 올립니다.
- 앞단 소켓이 끊기면 그 연결의 구독을 모두 해제합니다.
- `DetailDemand(off)` 이후 도착한 `PubDetail`은 서버가 드롭합니다. 클라이언트 중지를 기다리지 않습니다.
- 수요가 없는데 상세를 계속 올리면 드롭 카운트를 올리고, 초당 상한을 넘기면 클라이언트 연결을 끊습니다.
- 상세 구독 중인 앞단이 느리면 상세는 최신 1장만 남기고 중간 프레임을 버립니다. 요약 틱과 이벤트는 별도 큐입니다.
- 지휘관이든 대원이든 상세에 보이는 필드는 대상 대원의 공유 프로필을 따릅니다. 클라이언트가 이미 걸러서 올립니다.

이 제어 덕분에 50명이 요약만 볼 때 업링크는 요약+이벤트만 남습니다.

## 재접속

- 클라이언트: 지수 백오프, 최대 5초. 재접속 후 Hello → 요약 키프레임 → 이벤트 링. 상세는 Demand가 다시 올 때만.
- 앞단: 끊기면 새 티켓을 받아 재접속하고 `RoomSnapshot`으로 화면을 다시 그립니다.
- 서버 재시작: 모든 룸이 비므로 클라이언트가 재접속합니다. 작전 권한은 인증 어댑터가 발급한 티켓으로 다시 확인됩니다.
- 게임 스트림만 끊기고 클라이언트-서버는 살아 있으면, 클라이언트가 summary에 `gameLink=down`을 넣고 마지막 값을 유지합니다.

[위키 홈](../README.md)
