# Table
total-rows = { $count ->
    [one] { $count } riga in totale
   *[other] { $count } righe in totale
}
passing-filter = { $count ->
    [one] { $count } corrisponde al filtro
   *[other] { $count } corrispondono al filtro
}
selected = { $count ->
    [one] { $count } selezionata
   *[other] { $count } selezionate
}

# Table Header
column-options = Opzioni colonna
filter-text = Filtra testo 🔍
search-hint = Cerca...
case-insensitive = Ignora maiuscole/minuscole
remove-filter = Rimuovi filtro
new-highlight-filter = Nuovo filtro evidenziazione 〽

toggle-sort = Cambia ordinamento ↕
current-ascending = (Attuale: crescente)
current-descending = (Attuale: decrescente)
regular-expression =
    Espressione regolare
    Se la regex non è valida, non viene filtrato nulla.

# Operations
operation-pending = Questa operazione è in attesa.
operation-at-least-one = Per usare questa operazione devi selezionare almeno una riga.
operation-one = Per usare questa operazione devi selezionare esattamente una riga.
operation-at-least-one-filtered = Per usare questa operazione devi filtrare la tabella.

error = Errore:
cancel = Annulla
close = Chiudi

copy-hovered-rows = Copia righe sotto il cursore
copy-rows = Copia righe

copy-hovered-rows-with-headers = Copia righe sotto il cursore (con intestazioni)
copy-rows-with-headers = Copia righe (con intestazioni)
select-filtered = Seleziona filtrate
deselect-filtered = Deseleziona filtrate

select-all = Seleziona tutto
deselect-all = Deseleziona tutto

# Lazy cells
cell-loading = Caricamento
cell-failed = Non riuscito
