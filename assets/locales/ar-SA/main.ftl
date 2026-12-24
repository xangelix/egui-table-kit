# Table
total-rows = { $count ->
    [zero] لا توجد صفوف
    [one] صف واحد إجمالاً
    [two] صفّان إجمالاً
    [few] { $count } صفوف إجمالاً
    [many] { $count } صفًا إجمالاً
   *[other] { $count } صف إجمالاً
}
passing-filter = المطابق لعامل التصفية: { $count }
selected = المحدد: { $count }

# Table Header
column-options = خيارات العمود
filter-text = تصفية النص 🔍
search-hint = بحث...
case-insensitive = تجاهل حالة الأحرف
remove-filter = إزالة عامل التصفية
new-highlight-filter = عامل تصفية تمييز جديد 〽

toggle-sort = تبديل الفرز ↕
current-ascending = (الحالي: تصاعدي)
current-descending = (الحالي: تنازلي)
regular-expression =
    تعبير نمطي
    إذا كان التعبير غير صالح، فلن تتم تصفية أي شيء.

# Operations
operation-pending = هذه العملية قيد الانتظار حاليًا.
operation-at-least-one = يجب تحديد صف واحد على الأقل لاستخدام هذه العملية.
operation-one = يجب تحديد صف واحد فقط لاستخدام هذه العملية.
operation-at-least-one-filtered = يجب تصفية الجدول لاستخدام هذه العملية.

error = خطأ:
cancel = إلغاء
close = إغلاق

copy-hovered-rows = نسخ الصفوف تحت المؤشر
copy-rows = نسخ الصفوف

copy-hovered-rows-with-headers = نسخ الصفوف تحت المؤشر (مع العناوين)
copy-rows-with-headers = نسخ الصفوف (مع العناوين)
select-filtered = تحديد الصفوف المصفّاة
deselect-filtered = إلغاء تحديد الصفوف المصفّاة

select-all = تحديد الكل
deselect-all = إلغاء تحديد الكل

# Lazy cells
cell-loading = جارٍ التحميل
cell-failed = فشل
