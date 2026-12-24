# Table
total-rows = { $count ->
    [one] { $count } linha no total
   *[other] { $count } linhas no total
}
passing-filter = { $count ->
    [one] { $count } corresponde ao filtro
   *[other] { $count } correspondem ao filtro
}
selected = { $count ->
    [one] { $count } selecionada
   *[other] { $count } selecionadas
}

# Table Header
column-options = Opções da Coluna
filter-text = Filtrar Texto 🔍
search-hint = Procurar...
case-insensitive = Não distinguir maiúsculas/minúsculas
remove-filter = Remover Filtro
new-highlight-filter = Novo Filtro de Realce 〽

toggle-sort = Alternar Ordenação ↕
current-ascending = (Atual: Ascendente)
current-descending = (Atual: Descendente)
regular-expression =
    Expressão Regular
    Se o regex for inválido, isto não filtrará nada.

# Operations
operation-pending = Esta operação está atualmente pendente.
operation-at-least-one = Deve selecionar pelo menos uma linha para utilizar esta operação.
operation-one = Deve selecionar exatamente uma linha para utilizar esta operação.
operation-at-least-one-filtered = Deve filtrar a tabela para utilizar esta operação.

error = Erro:
cancel = Cancelar
close = Fechar

copy-hovered-rows = Copiar Linhas sob o Cursor
copy-rows = Copiar Linhas

copy-hovered-rows-with-headers = Copiar Linhas sob o Cursor (com Cabeçalhos)
copy-rows-with-headers = Copiar Linhas (com Cabeçalhos)
select-filtered = Selecionar Filtradas
deselect-filtered = Desselecionar Filtradas

select-all = Selecionar Tudo
deselect-all = Desselecionar Tudo

# Lazy cells
cell-loading = A carregar
cell-failed = Falhou
