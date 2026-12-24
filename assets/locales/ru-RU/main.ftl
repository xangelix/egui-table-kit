# Table
total-rows = { $count ->
    [one] Всего { $count } строка
    [few] Всего { $count } строки
    [many] Всего { $count } строк
   *[other] Всего { $count } строки
}
passing-filter = соответствуют фильтру: { $count }
selected = выделено: { $count }

# Table Header
column-options = Параметры столбца
filter-text = Фильтр по тексту 🔍
search-hint = Поиск...
case-insensitive = Без учёта регистра
remove-filter = Удалить фильтр
new-highlight-filter = Новый фильтр выделения 〽

toggle-sort = Переключить сортировку ↕
current-ascending = (Сейчас: по возрастанию)
current-descending = (Сейчас: по убыванию)
regular-expression =
    Регулярное выражение
    Если выражение неверно, ничего не будет отфильтровано.

# Operations
operation-pending = Эта операция ожидает выполнения.
operation-at-least-one = Чтобы использовать эту операцию, выделите хотя бы одну строку.
operation-one = Чтобы использовать эту операцию, выделите ровно одну строку.
operation-at-least-one-filtered = Чтобы использовать эту операцию, отфильтруйте таблицу.

error = Ошибка:
cancel = Отмена
close = Закрыть

copy-hovered-rows = Копировать строки под курсором
copy-rows = Копировать строки

copy-hovered-rows-with-headers = Копировать строки под курсором (с заголовками)
copy-rows-with-headers = Копировать строки (с заголовками)
select-filtered = Выделить отфильтрованные
deselect-filtered = Снять выделение с отфильтрованных

select-all = Выделить всё
deselect-all = Снять выделение

# Lazy cells
cell-loading = Загрузка
cell-failed = Ошибка
