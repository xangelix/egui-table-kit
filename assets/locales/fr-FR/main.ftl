# Table
total-rows = { $count ->
    [one] { $count } ligne au total
   *[other] { $count } lignes au total
}
passing-filter = { $count ->
    [one] { $count } correspond au filtre
   *[other] { $count } correspondent au filtre
}
selected = { $count ->
    [one] { $count } sélectionnée
   *[other] { $count } sélectionnées
}

# Table Header
column-options = Options de colonne
filter-text = Texte du filtre 🔍
search-hint = Rechercher...
case-insensitive = Insensible à la casse
remove-filter = Supprimer le filtre
new-highlight-filter = Nouveau filtre de surbrillance 〽

toggle-sort = Basculer le tri ↕
current-ascending = (Actuel : Croissant)
current-descending = (Actuel : Décroissant)
regular-expression =
    Expression régulière
    Si la regex est invalide, cela ne filtrera rien.

# Operations
operation-pending = Cette opération est actuellement en attente.
operation-at-least-one = Vous devez sélectionner au moins une ligne pour utiliser cette opération.
operation-one = Vous devez sélectionner exactement une ligne pour utiliser cette opération.
operation-at-least-one-filtered = Vous devez filtrer le tableau pour utiliser cette opération.

error = Erreur :
cancel = Annuler
close = Fermer

copy-hovered-rows = Copier les lignes survolées
copy-rows = Copier les lignes

copy-hovered-rows-with-headers = Copier les lignes survolées (avec en-têtes)
copy-rows-with-headers = Copier les lignes (avec en-têtes)
select-filtered = Sélectionner les éléments filtrés
deselect-filtered = Désélectionner les éléments filtrés

select-all = Tout sélectionner
deselect-all = Tout désélectionner

# Lazy cells
cell-loading = Chargement
cell-failed = Échec
