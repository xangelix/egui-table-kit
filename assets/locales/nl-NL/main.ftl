# Table
total-rows = { $count ->
    [one] { $count } rij in totaal
   *[other] { $count } rijen in totaal
}
passing-filter = { $count ->
    [one] { $count } voldoet aan het filter
   *[other] { $count } voldoen aan het filter
}
selected = { $count } geselecteerd

# Table Header
column-options = Kolomopties
filter-text = Tekst filteren 🔍
search-hint = Zoeken...
case-insensitive = Hoofdletterongevoelig
remove-filter = Filter verwijderen
new-highlight-filter = Nieuw markeringsfilter 〽

toggle-sort = Sortering wisselen ↕
current-ascending = (Huidig: oplopend)
current-descending = (Huidig: aflopend)
regular-expression =
    Reguliere expressie
    Bij een ongeldige regex wordt er niets gefilterd.

# Operations
operation-pending = Deze bewerking is in behandeling.
operation-at-least-one = Selecteer minstens één rij om deze bewerking te gebruiken.
operation-one = Selecteer precies één rij om deze bewerking te gebruiken.
operation-at-least-one-filtered = Filter de tabel om deze bewerking te gebruiken.

error = Fout:
cancel = Annuleren
close = Sluiten

copy-hovered-rows = Rijen onder de cursor kopiëren
copy-rows = Rijen kopiëren

copy-hovered-rows-with-headers = Rijen onder de cursor kopiëren (met kopteksten)
copy-rows-with-headers = Rijen kopiëren (met kopteksten)
select-filtered = Gefilterde selecteren
deselect-filtered = Gefilterde deselecteren

select-all = Alles selecteren
deselect-all = Alles deselecteren

# Lazy cells
cell-loading = Laden
cell-failed = Mislukt
