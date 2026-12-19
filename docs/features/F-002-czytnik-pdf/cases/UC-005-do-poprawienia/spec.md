# UC-005 — Widok „Do poprawienia”

[Intencja](intent.md)

Użytkownik otwiera widok „Do poprawienia” dla biblioteki.

- KA-01 — Lista obejmuje publikacje z błędną wartością pola archiwum oraz wszystkie publikacje uczestniczące w konflikcie numeru. Przy każdej widać przyczynę zgodną z [regułami dopasowania](../UC-002-dopasowanie/spec.md).
- KA-02 — Po poprawieniu danych i ponownej ocenie numerów lista zawiera wyłącznie nadal aktualne problemy.

- KA-03 — Element drzewa „Do poprawienia” pojawia się po wykryciu pierwszego błędnego numeru, konfliktu numerów, materiału bez opisu lub odłożonego konfliktu usunięcia z edycją. Pozostaje widoczny, dopóki istnieje taki problem, i znika po rozwiązaniu ostatniego.

- KA-04 — Przy numerze materiału bez opisu widać nazwy dopasowanych plików i katalogów oraz akcję [„Utwórz opis dla tego materiału”](../UC-006-opis-dla-materialu/spec.md).

- KA-05 — Użytkownik może bezpośrednio ze zgłoszenia otworzyć wybrany materiał przed utworzeniem opisu. PDF otwiera się w czytniku programu, katalog w menedżerze plików, a pozostałe pliki w skojarzonej aplikacji.

- KA-06 — Odłożony konflikt prowadzi do [porównania pól i wyboru dla publikacji (F-001 UC-021)](../../../F-001-biblioteka-zotero/cases/UC-021-konflikt-usuniecia/spec.md).

- KA-07 — Widok obejmuje również kolizję numerów wykrytą przy [pierwszym połączeniu konta (F-001 UC-024)](../../../F-001-biblioteka-zotero/cases/UC-024-start-offline/spec.md) i wskazuje oba opisy.
- Przy sprawdzaniu powtórzonego numeru liczą się publikacje poza koszem. Gdy zostaje jedna aktywna publikacja, zgłoszenie powtórzenia znika. Przywrócenie kolejnego opisu o tym numerze ponownie zgłasza wszystkie aktywne publikacje z tym numerem.

Aktywne opisy o wspólnym numerze są zestawione pod tym numerem, po dwa w każdym wierszu. Każdy opis można wybrać lub wyszukać jego materiał po tytule.

- KA-08 — Użytkownik może zatwierdzić wspólny numer dla dwóch różnych opisów. Pozostałe pary i niezależne konflikty nadal wymagają sprawdzenia.

- KA-09 — Wspólny ISBN i co najmniej jeden wspólny plik w indeksie materiałów automatycznie wykluczają parę. Sam numer katalogowy lub sam ISBN nie wystarczają. Edycja danych i odświeżenie materiałów wymuszają ponowną ocenę.

Dla reguły wspólnego ISBN pierwszeństwo ma poprawny numer z pola ISBN. Jeśli brak poprawnego numeru, filtr odczytuje oznaczone wiersze „ISBN: …” z pola Dodatkowe.

- KA-10 — Wiersz publikacji pokazuje przypisane materiały przed tytułem, a po nim podane strony. Pierwszeństwo ma pole Strony, następnie oznaczony wiersz Pages lub Strony w Dodatkowych.

- KA-11 — Dwa artykuły czasopisma z tym samym niepustym tytułem czasopisma, tomem i plikiem w indeksie pomijamy jako parę. W tytule ignorujemy wielkość liter i nadmiarowe odstępy. Numer zeszytu nie wpływa na wynik.

KA-12 — Dla pary tekst–jego książka wspólny numer jest poprawny także bez zgodnego ISBN i podczas pracy offline. Dotyczy rozdziałów i tekstów historycznych. Po odłączeniu ponownie oceniamy parę, a trzeci niezależny rekord nadal podlega sprawdzeniu.

KA-13 — Dwa teksty o tym samym numerze przypisane do tej samej aktywnej książki pomijamy jako parę. Niepowiązany tekst nadal wymaga przypisania.

KA-14 — Akcje wspólnego numeru tworzą jeden rząd kompaktowych przycisków. Każde wyszukiwanie wskazuje stronę porównania. Rząd zawija się przy braku miejsca.

KA-15 — Jedna akcja przy numerze pozwala wybrać niepowiązane teksty, wskazać książkę lub utworzyć ją pod wpisanym tytułem i zapisać powiązania rozdziałów atomowo.
