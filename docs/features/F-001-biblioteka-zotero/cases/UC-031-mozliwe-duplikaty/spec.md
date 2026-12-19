# UC-031 Możliwe duplikaty

[Intencja](intent.md)

- KA-01 — W pierwszej wersji użytkownik może otworzyć „Możliwe duplikaty” z drzewa biblioteki i przejrzeć wskazane opisy. Gdy brak pasujących par, widok pokazuje pusty wynik.
- KA-02 — Wspólny niepusty DOI wskazuje parę do oceny również przy drobnych różnicach tytułu, z zastrzeżeniem reguły tomu z KA-04.
- KA-03 — Gdy DOI brakuje w jednym lub obu opisach albo oba opisy mają różne DOI, para kwalifikuje się do oceny przy zgodności tytułu i pierwszego autora oraz zgodności obu znanych lat publikacji oraz spełnieniu reguły tomu z KA-04.
- KA-04 — Dwa wpisane, różne tomy wykluczają parę także przy identycznym DOI. Zapisy tomu „II”, „2” i „02” są traktowane jako trzy różne wartości. Jednakowe tomy lub brak tomu w jednym albo obu opisach pozwalają ocenić parę według KA-02 lub KA-03.
- KA-05 — Przy wykrywaniu duplikatów program porównuje identyfikator DOI bez względu na wielkość liter, zarówno w zapisie samodzielnym, jak i z prefiksem `doi:` lub `https://doi.org/`. Równoważne zapisy spełniają warunek wspólnego DOI z KA-02.
- KA-06 — W porównaniu opisów cały tytuł wraz z podtytułem porównujemy po ujednoliceniu wielkości liter, polskich znaków (w tym ł/Ł), odstępów i interpunkcji. Ciąg znaków interpunkcyjnych lub odstępów stanowi jeden separator, a skrajne separatory są pomijane. Kolejność słów i cyfry mają znaczenie. W podpowiedziach tytułów wielkość liter i znaki diakrytyczne zachowują znaczenie. Widok pary pokazuje oryginalną pisownię.
- KA-07 — W porównaniu według metadanych wymagane są niepusty tytuł i pierwszy autor w obu opisach. Dla osoby porównujemy pełne nazwisko oraz pierwsze imię lub jego inicjał, pomijając wielkość liter i polskie znaki. Dwa pełne imiona muszą być zgodne. Samo nazwisko bez imienia lub inicjału nie wystarcza. Dla autora instytucjonalnego wymagamy zgodności całej nazwy według zasad porównania tytułu. Bierzemy pierwszego autora w kolejności opisu, pomijając osoby w innych rolach.
- KA-08 — Przy porównaniu według metadanych dwa ustalone lata publikacji muszą być równe. Brak ustalonego roku po jednej lub obu stronach pozwala wskazać parę na podstawie tytułu, pierwszego autora i reguły tomu. Do porównania służy rok publikacji, niezależnie od daty dodania opisu.
- KA-09 — Widok porównuje parami bieżące opisy publikacji w osobistej bibliotece poza koszem. Jedna para pojawia się raz, również przy przypisaniu publikacji do wielu kolekcji. Każda wyświetlona para samodzielnie spełnia reguły. Widok podaje powód wskazania (wspólny DOI albo zgodne metadane) i pokazuje oba DOI, lata i tomy, również gdy pola są puste.
- KA-10 — Po ponownym otwarciu widoku wynik uwzględnia aktualny stan po imporcie, odświeżeniu, edycji, przeniesieniu do kosza lub przywróceniu. Oglądanie pary zachowuje metadane i historię obu opisów.

Przy porównywaniu DOI i tomów pomijamy skrajne odstępy. Puste pole DOI, sam prefiks i wartość bez identyfikatora w postaci `10.<cyfry>/<niepusty sufiks>` kierują parę do porównania według metadanych. W tomie zachowujemy zapis wewnątrz pola, w tym zera wiodące.

Punktem odniesienia dla porównania tekstu i inicjałów jest [kod wykrywania duplikatów Zotero](https://github.com/zotero/zotero/blob/main/chrome/content/zotero/xpcom/duplicates.js). W tym projekcie obowiązują powyższe reguły pierwszego autora, roku i tomu.

- KA-11 — Pary i opisy wewnątrz par są uporządkowane według tytułów. Wiersze wypełniają szerokość listy niezależnie od długości tytułu.

- KA-12 — Wspólny ISBN i co najmniej jeden wspólny plik w indeksie materiałów automatycznie wykluczają parę. Sam numer katalogowy lub sam ISBN nie wystarczają. Edycja danych i odświeżenie materiałów wymuszają ponowną ocenę.

Dla reguły wspólnego ISBN pierwszeństwo ma poprawny numer z pola ISBN. Jeśli brak poprawnego numeru, filtr odczytuje oznaczone wiersze „ISBN: …” z pola Dodatkowe.

- KA-13 — Dwa artykuły czasopisma z tym samym niepustym tytułem czasopisma, tomem i plikiem w indeksie pomijamy jako parę. W tytule ignorujemy wielkość liter i nadmiarowe odstępy. Numer zeszytu nie wpływa na wynik.
