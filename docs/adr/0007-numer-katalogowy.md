# ADR-0007 — Powiązanie publikacji z materiałami według numeru katalogowego

Status — przyjęty, 2026-12-03

Użytkownik ma własny katalog z ponumerowanymi plikami. Rozważane wcześniej ręczne dołączanie i kopiowanie plików wymagałoby dodatkowej pracy przy istniejącej bibliotece. Program korzysta z dotychczasowej numeracji i otwiera zasoby w miejscu ich przechowywania. Pole „Miejsce w archiwum” ma pierwszeństwo przed numerem z abstraktu. Jeden numer może wskazywać kilka PDF-ów z literowymi sufiksami.

PDF-y otwiera czytnik programu. Dla publikacji bez PDF-u otwarcie przypisanego katalogu lub pliku innego typu obsługuje system operacyjny. Działanie zależy od dostępności zasobu pod jego lokalną ścieżką.

[Plan dopasowania](../features/F-002-czytnik-pdf/cases/UC-002-dopasowanie/plan.md) · [Plan otwierania przez system](../features/F-002-czytnik-pdf/cases/UC-003-otwarcie-systemowe/plan.md)

Numeracja zaczyna się od 0001 i zachowuje czterocyfrowy zapis. W starszych opisach z pustym polem archiwum numer zajmuje pierwsze cztery znaki abstraktu. Program dopasowuje wyłącznie bezpośrednie wpisy katalogu głównego. Katalog materiałów nosi nazwę równą numerowi. Pliki każdego typu mogą mieć literowy sufiks przed rozszerzeniem.
