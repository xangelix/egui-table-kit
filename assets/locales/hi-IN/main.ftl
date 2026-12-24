# Table
total-rows = { $count ->
    [one] कुल { $count } पंक्ति
   *[other] कुल { $count } पंक्तियाँ
}
passing-filter = { $count ->
    [one] { $count } पंक्ति फ़िल्टर से मेल खाती है
   *[other] { $count } पंक्तियाँ फ़िल्टर से मेल खाती हैं
}
selected = { $count } चयनित

# Table Header
column-options = कॉलम विकल्प
filter-text = टेक्स्ट फ़िल्टर करें 🔍
search-hint = खोजें...
case-insensitive = छोटे-बड़े अक्षरों का अंतर न करें
remove-filter = फ़िल्टर हटाएँ
new-highlight-filter = नया हाईलाइट फ़िल्टर 〽

toggle-sort = क्रम बदलें ↕
current-ascending = (वर्तमान: आरोही)
current-descending = (वर्तमान: अवरोही)
regular-expression =
    रेगुलर एक्सप्रेशन
    यदि एक्सप्रेशन अमान्य है, तो यह कुछ भी फ़िल्टर नहीं करेगा।

# Operations
operation-pending = यह ऑपरेशन अभी पेंडिंग है।
operation-at-least-one = इस ऑपरेशन का उपयोग करने के लिए आपको कम से कम एक पंक्ति का चयन करना होगा।
operation-one = इस ऑपरेशन का उपयोग करने के लिए आपको ठीक एक पंक्ति का चयन करना होगा।
operation-at-least-one-filtered = इस ऑपरेशन का उपयोग करने के लिए आपको टेबल को फ़िल्टर करना होगा।

error = त्रुटि:
cancel = रद्द करें
close = बंद करें

copy-hovered-rows = होवर की गई पंक्तियाँ कॉपी करें
copy-rows = पंक्तियाँ कॉपी करें

copy-hovered-rows-with-headers = होवर की गई पंक्तियाँ कॉपी करें (हेडर्स के साथ)
copy-rows-with-headers = पंक्तियाँ कॉपी करें (हेडर्स के साथ)
select-filtered = फ़िल्टर किए गए को चुनें
deselect-filtered = फ़िल्टर किए गए को अचयनित करें

select-all = सभी चुनें
deselect-all = सभी को अचयनित करें

# Lazy cells
cell-loading = लोड हो रहा है
cell-failed = विफल
