# Opis publikacji z AI

KA-01 — Z propozycji ISBN wyszukać wydanie w obu katalogach jednym kliknięciem. Otworzyć szkic AI dla wskazanego tekstu, wybrać strony PDF lub wkleić tekst. Przed wysłaniem obejrzeć cały materiał. Błąd usługi pozwala ponowić próbę.

KA-02 — Po analizie sprawdzić źródło pola i role twórców, poprawić wartości. Porównać ISBN z propozycją, uzupełnić obecny opis jako książkę albo dodać książkę i przypisać tekst.

KA-03 — Umieścić PDF w katalogu materiałów, odświeżyć, przygotować opis, zatwierdzić i otworzyć plik z karty. Numerowany PDF zachowuje nazwę, pozostały otrzymuje wolny numer przy zapisie. Ponowienie lub zniknięcie pliku nie tworzy drugiego rekordu.

KA-04 — Uruchomić instalację na A:/2/Librarian, otworzyć dotychczasową bibliotekę z Data, sprawdzić ikonę programu i pobieranie modelu do Data/Models. Generowanie ma korzystać z dołączonego procesu lokalnego.

KA-05 — Po otwarciu okna dla rekordu z numerem katalogowym obok „Wybierz PDF…” widać nazwy pasujących plików PDF z wybranego katalogu. Kliknięcie nazwy wybiera źródło do analizy. Przy braku dopasowania nadal dostępny jest wybór ręczny.

KA-06 — „Wybierz PDF…” otwiera okno systemowe w katalogu skonfigurowanym przez Materiały. Dla opisu ze starszym numerem na początku streszczenia pasujący plik jest widoczny na równi z plikami numerowanymi przez pole archiwum.

KA-07 — Nowa biblioteka czeka na wybór katalogu materiałów. Przy zmianie położenia instalacji dane są odczytywane względem EXE, a wybrana lokalizacja zewnętrznych PDF-ów jest zachowana.

KA-08 — Przy wybranym PDF domyślnie analizować pierwsze 5 stron lub cały krótszy dokument. Przyciski − i + zmieniają zakres o jedną stronę (minimum 1). W trybie Cały PDF uwzględnić także strony po dwudziestej. Zachować ręczny wybór stron i tekst wklejony bez pliku. Czytać tekst stron, stosować obraz dla skanów, pokazywać postęp i jeden szkic do zatwierdzenia.

KA-09 — Szkic kapitalizuje wyrazy tytułu z wyjątkiem słów łączących i oddziela rozpoznany podtytuł dwukropkiem. Osoby mają osobne pola imienia i nazwiska.

KA-10 — Rozbieżne numery z rekordu i odczytu AI są widoczne jednocześnie. Przy ISBN można obejrzeć fragment analizowanego tekstu lub obrazu. Edycja pola nie zmienia pierwotnego odczytu.

KA-11 — Dla istniejącej propozycji trzy akcje w jednym wierszu zapisują książkę w miejscu lub tworzą książkę z powiązanym tekstem historycznym albo rozdziałem. Oba powiązane rekordy zapisują się atomowo.
KA-12 — Przycisk przy tekście w rozwiniętej grupie ISBN otwiera szkic książki z tego rekordu i jego grupy. Zapis i anulowanie działają jak w dotychczasowym oknie szkicu.
KA-13 — W trybie książki analizujemy strony osobno. Tytuł i osoby ze strony tytułowej mają pierwszeństwo przed opisem katalogowym. Pomijamy dane z rozdziałów i spisów treści. Import nowego PDF pozwala jawnie wybrać ten sam tryb.
KA-14 — Kapitalizacja obejmuje również czasopismo, serię, wydawcę, miejsce, tekst wydania i nazwy osób lub instytucji. Zachowujemy identyfikatory, daty, paginację i cytaty. Początkowe inicjały z kropką przy nazwisku przenosimy do imion, o ile pozostaje pełne nazwisko.
KA-15 — W szkicu z propozycji pusty ISBN jest wstępnie uzupełniany numerem grupy z zachowaniem informacji o braku odczytu AI. Rozbieżny odczyt wymaga wyboru. Formularz zajmuje centralny panel i umożliwia powrót bez zapisu.
KA-16 — Trzy akcje zatwierdzania szkicu mają wspólną szerokość dobraną do najdłuższej etykiety.

KA-17 — W trybie książki formularz rozdziela tom i serię. Dla stron tekstowych osoby muszą mieć potwierdzenie w treści strony. Pełna strona tytułowa z podpisem redaktora ma pierwszeństwo przed półtytułem.

KA-18 — Po odczycie Y. Kowalski szkic przyjmuje jedno zgodne pełne rozwinięcie z aktywnej biblioteki. Przy konkurencyjnych rozwinięciach pozostaje skrót. W odwrotnym kierunku formularz pokazuje warianty i liczbę publikacji. Dopiero zaznaczenie propozycji i zapis szkicu aktualizują wskazane rekordy wraz z historią i kolejką synchronizacji. Anulowanie pozostawia bazę bez zmian.

KA-19 — Książka dodana ze szkicu do rozdziału albo dokumentu historycznego przejmuje sygnaturę według UC-035 KA-23.

KA-20 — Samodzielny szkic można zapisać z każdym typem bibliograficznym z formularza nowej publikacji. Przy dodawaniu książki nadrzędnej nadal obowiązuje typ książki.

KA-21 — Po otwarciu formularza z PDF-em widać pierwszą stronę. Użytkownik może przejść na inną stronę bez zmiany zakresu analizy, a podczas pracy AI nadal widzi podgląd. Przeciągnięcie separatora zmienia udział podglądu w panelu i zapisuje go w settings.json. W wąskim panelu podgląd znajduje się pod formularzem.

KA-22 — Podgląd korzysta z nawigacji, powiększeń, przewijania i zaznaczania tekstu regularnego czytnika. Pokazuje po jednej stronie, pomija analizę par i zachowuje rozmiar ustalony separatorem. Kopiowanie z pola formularza zachowuje jego zaznaczenie.

KA-23 — Dla strony z samą stopką zamówienia w warstwie tekstowej analizowany jest obraz. Dane osobowe z oznaczenia Order # z numerem są odrzucane przy scalaniu wyników. Tytuł i osoby pochodzą z treści wydawniczej.

KA-24 — W polu serii, publikacji, miejsca wydania, wydawcy lub języka wpisz fragment nazwy użytej w bibliotece. Podpowiedzi miejsca, wydawcy i języka pochodzą z odpowiedniego pola w opisach poza koszem. Strzałki góra i dół podświetlają pasujące nazwy, Enter przyjmuje wybraną. Można zachować własny tekst.

KA-25 — Uruchomić generowanie opisu. Gdy odpowiedź urywa się wewnątrz tekstu JSON, aplikacja ponawia analizę tej samej treści z większym limitem. Kompletny szkic trafia do weryfikacji. Ponowne ucięcie kończy próbę komunikatem po polsku, bez zapisania fragmentu.

KA-26 — Wybierz PDF i przygotuj szkic z metadanych bez modelu. Pierwszeństwo ma niepusty tytuł osadzony w PDF. Przy jego braku tytułem jest nazwa bez ostatniego rozszerzenia. Po błędzie AI dla wybranego pliku formularz automatycznie pokazuje taki szkic z informacją o źródle. Można go poprawić, anulować lub jawnie zatwierdzić.

KA-27 — Po analizie stron lub wklejonego tekstu szkic pokazuje ISBN rozpoznany z kontrolą sumy. Przy kilku numerach użytkownik wskazuje wydanie. Dla skanów model może wykonać dodatkowy odczyt numeru.

KA-28 — Po przygotowaniu szkicu pojedynczy poprawny ISBN uruchamia wyszukiwanie katalogowe w tle. Przy wielu numerach wyszukiwany jest wybrany ISBN. Wynik można wykorzystać do uzupełnienia pustych pól. Brak wyniku i błąd sieci zachowują szkic.

KA-29 — Każdemu rozpoznanemu ISBN w szkicu towarzyszy odsyłacz do wyszukiwania tego numeru w WorldCat. Otwarcie nie zmienia szkicu.

KA-30 — Wyszukiwanie w szkicu korzysta z BN, K10plus, Open Library i Crossref w tej kolejności. Po braku bezpośredniego dopasowania lub błędzie sprawdza następny dostępny katalog.

KA-31 — Biblioteka Narodowa jest dostępna bez konfiguracji klucza. Propozycja wydania wymaga zgodnego ISBN w polu MARC 020a.

KA-32 — Przed generowaniem opisu oraz w widoku konfiguracji AI widoczna jest lista wyboru dwóch lokalnych modeli: Gemma 4 12B i Qwen3-VL 8B, ze stanem gotowości w `Data/Models`. Wybrany model zapisuje się w `settings.json`, determinuje plik uruchamiany w `llama-server.exe` (dla Gemma 4 12B z wyłączonym trybem rozumowania `--reasoning off`) oraz model pobierany przyciskiem pobierania do `Data/Models` z weryfikacją SHA-256.

KA-33 — Każdy model korzysta z własnego pliku blokady `download-<id>.lock` oraz kodowania UTF-8 komunikatów skryptu pobierania. Gdy pobieranie wybranego modelu trwa już w tle, formularz wykrywa aktywną blokadę, pokazuje bieżący pasek postępu i ukrywa ponowny przycisk pobierania zamiast zwracać surowy błąd systemu. Pobieranie jednego modelu nie blokuje pobrania drugiego.

KA-34 — W szkicu AI pole Wydanie (`edition`) jest normalizowane do samej liczby wydania (z zapisu arabskiego, rzymskiego lub słownego po polsku i angielsku; bez liczby pole pozostaje puste), a pole Data (`date`) wyłącznie do 4-cyfrowego roku. Prompt dla modelu przekazuje te reguły, zawiera pole `volume` oraz instrukcję zamiany odmienionych polskich imion i nazwisk na mianownik, a kontrola dowodów strony książkowej akceptuje odmienione formy polskie.

KA-35 — Po przygotowaniu szkicu aplikacja porównuje każdą osobę z zapisami w aktywnej bibliotece (uwzględniając inicjały, dodatkowe imiona i polskie znaki diakrytyczne). Gdy istnieją podobne, lecz nie identyczne formy (np. `J. Kowalski`, `Jan Kowalski`, `Jan K. Kowalski`), formularz udostępnia przy osobach wybór między wariantem z AI a wariantami z biblioteki z liczbą publikacji. Jednoznacznie pełniejsza forma z biblioteki jest wybierana domyślnie z możliwością przełączenia na AI; przy pełniejszej formie z AI domyślnie wybrana jest forma z AI z opcją aktualizacji wcześniejszych opisów w bibliotece.
