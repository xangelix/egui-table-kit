# Table
total-rows = { $count ->
    [one] Łącznie { $count } wiersz
    [few] Łącznie { $count } wiersze
    [many] Łącznie { $count } wierszy
   *[other] Łącznie { $count } wiersza
}
passing-filter = spełniające filtr: { $count }
selected = zaznaczone: { $count }

# Table Header
column-options = Opcje kolumny
filter-text = Filtruj tekst 🔍
search-hint = Szukaj...
case-insensitive = Ignoruj wielkość liter
remove-filter = Usuń filtr
new-highlight-filter = Nowy filtr wyróżnienia 〽

toggle-sort = Przełącz sortowanie ↕
current-ascending = (Obecnie: rosnąco)
current-descending = (Obecnie: malejąco)
regular-expression =
    Wyrażenie regularne
    Jeśli wyrażenie jest nieprawidłowe, nic nie zostanie odfiltrowane.

# Operations
operation-pending = Ta operacja oczekuje na wykonanie.
operation-at-least-one = Aby użyć tej operacji, zaznacz co najmniej jeden wiersz.
operation-one = Aby użyć tej operacji, zaznacz dokładnie jeden wiersz.
operation-at-least-one-filtered = Aby użyć tej operacji, przefiltruj tabelę.

error = Błąd:
cancel = Anuluj
close = Zamknij

copy-hovered-rows = Kopiuj wiersze pod kursorem
copy-rows = Kopiuj wiersze

copy-hovered-rows-with-headers = Kopiuj wiersze pod kursorem (z nagłówkami)
copy-rows-with-headers = Kopiuj wiersze (z nagłówkami)
select-filtered = Zaznacz przefiltrowane
deselect-filtered = Odznacz przefiltrowane

select-all = Zaznacz wszystko
deselect-all = Odznacz wszystko

# Lazy cells
cell-loading = Wczytywanie
cell-failed = Niepowodzenie
