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
column-options = Opções da coluna
filter-text = Filtrar texto 🔍
search-hint = Pesquisar...
case-insensitive = Ignorar maiúsculas/minúsculas
remove-filter = Remover filtro
new-highlight-filter = Novo filtro de destaque 〽

toggle-sort = Alternar ordenação ↕
current-ascending = (Atual: crescente)
current-descending = (Atual: decrescente)
regular-expression =
    Expressão regular
    Se a regex for inválida, nada será filtrado.

# Operations
operation-pending = Esta operação está pendente.
operation-at-least-one = Selecione pelo menos uma linha para usar esta operação.
operation-one = Selecione exatamente uma linha para usar esta operação.
operation-at-least-one-filtered = Filtre a tabela para usar esta operação.

error = Erro:
cancel = Cancelar
close = Fechar

copy-hovered-rows = Copiar linhas sob o cursor
copy-rows = Copiar linhas

copy-hovered-rows-with-headers = Copiar linhas sob o cursor (com cabeçalhos)
copy-rows-with-headers = Copiar linhas (com cabeçalhos)
select-filtered = Selecionar filtradas
deselect-filtered = Desmarcar filtradas

select-all = Selecionar tudo
deselect-all = Desmarcar tudo

# Lazy cells
cell-loading = Carregando
cell-failed = Falhou
