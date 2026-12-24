# Table
total-rows = { $count ->
    [one] 총 { $count }개 행
   *[other] 총 { $count }개 행
}
passing-filter = 필터 통과 { $count }개
selected = 선택됨 { $count }개

# Table Header
column-options = 열 옵션
filter-text = 텍스트 필터 🔍
search-hint = 검색...
case-insensitive = 대소문자 구분 안 함
remove-filter = 필터 제거
new-highlight-filter = 새 강조 필터 〽

toggle-sort = 정렬 전환 ↕
current-ascending = (현재: 오름차순)
current-descending = (현재: 내림차순)
regular-expression =
    정규 표현식
    유효하지 않은 정규식인 경우 필터링되지 않습니다.

# Operations
operation-pending = 작업이 대기 중입니다.
operation-at-least-one = 이 작업을 사용하려면 최소 한 개의 행을 선택해야 합니다.
operation-one = 이 작업을 사용하려면 정확히 한 개의 행을 선택해야 합니다.
operation-at-least-one-filtered = 이 작업을 사용하려면 테이블을 필터링해야 합니다.

error = 오류:
cancel = 취소
close = 닫기

copy-hovered-rows = 마우스 오버된 행 복사
copy-rows = 행 복사

copy-hovered-rows-with-headers = 마우스 오버된 행 복사 (헤더 포함)
copy-rows-with-headers = 행 복사 (헤더 포함)
select-filtered = 필터링된 항목 선택
deselect-filtered = 필터링된 항목 선택 해제

select-all = 전체 선택
deselect-all = 전체 선택 해제

# Lazy cells
cell-loading = 불러오는 중
cell-failed = 실패
