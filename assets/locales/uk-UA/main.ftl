# Table
total-rows = { $count ->
    [one] Усього { $count } рядок
    [few] Усього { $count } рядки
    [many] Усього { $count } рядків
   *[other] Усього { $count } рядка
}
passing-filter = відповідають фільтру: { $count }
selected = виділено: { $count }

# Table Header
column-options = Параметри стовпця
filter-text = Фільтр за текстом 🔍
search-hint = Пошук...
case-insensitive = Без урахування регістру
remove-filter = Вилучити фільтр
new-highlight-filter = Новий фільтр виділення 〽

toggle-sort = Перемкнути сортування ↕
current-ascending = (Зараз: за зростанням)
current-descending = (Зараз: за спаданням)
regular-expression =
    Регулярний вираз
    Якщо вираз неправильний, нічого не буде відфільтровано.

# Operations
operation-pending = Ця операція очікує на виконання.
operation-at-least-one = Щоб скористатися цією операцією, виділіть хоча б один рядок.
operation-one = Щоб скористатися цією операцією, виділіть рівно один рядок.
operation-at-least-one-filtered = Щоб скористатися цією операцією, відфільтруйте таблицю.

error = Помилка:
cancel = Скасувати
close = Закрити

copy-hovered-rows = Копіювати рядки під курсором
copy-rows = Копіювати рядки

copy-hovered-rows-with-headers = Копіювати рядки під курсором (із заголовками)
copy-rows-with-headers = Копіювати рядки (із заголовками)
select-filtered = Виділити відфільтровані
deselect-filtered = Зняти виділення з відфільтрованих

select-all = Виділити все
deselect-all = Зняти виділення

# Lazy cells
cell-loading = Завантаження
cell-failed = Помилка
