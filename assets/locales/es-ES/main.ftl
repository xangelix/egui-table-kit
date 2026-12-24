# Table
total-rows = { $count ->
    [one] { $count } fila en total
   *[other] { $count } filas en total
}
passing-filter = { $count ->
    [one] { $count } cumple el filtro
   *[other] { $count } cumplen el filtro
}
selected = { $count ->
    [one] { $count } seleccionada
   *[other] { $count } seleccionadas
}

# Table Header
column-options = Opciones de columna
filter-text = Filtrar texto 🔍
search-hint = Buscar...
case-insensitive = No distinguir mayúsculas/minúsculas
remove-filter = Eliminar filtro
new-highlight-filter = Nuevo filtro de resaltado 〽

toggle-sort = Alternar orden ↕
current-ascending = (Actual: Ascendente)
current-descending = (Actual: Descendente)
regular-expression =
    Expresión regular
    Si la regex no es válida, no filtrará nada.

# Operations
operation-pending = Esta operación está actualmente pendiente.
operation-at-least-one = Debe seleccionar al menos una fila para usar esta operación.
operation-one = Debe seleccionar exactamente una fila para usar esta operación.
operation-at-least-one-filtered = Debe filtrar la tabla para usar esta operación.

error = Error:
cancel = Cancelar
close = Cerrar

copy-hovered-rows = Copiar filas bajo el cursor
copy-rows = Copiar filas

copy-hovered-rows-with-headers = Copiar filas bajo el cursor (con encabezados)
copy-rows-with-headers = Copiar filas (con encabezados)
select-filtered = Seleccionar filtrados
deselect-filtered = Deseleccionar filtrados

select-all = Seleccionar todo
deselect-all = Deseleccionar todo

# Lazy cells
cell-loading = Cargando
cell-failed = Error
