# UC-016 — Specyfikacja edycji metadanych

[Intencja](intent.md)

Użytkownik zaznacza publikację i klika edytowalne pole w prawym panelu. Wpisuje wartość i kończy edycję, pozostając przy tej samej publikacji. Wzorcem interakcji jest edytor metadanych Zotero.

- KA-01 — Użytkownik może zmienić wypełnione pole lub uzupełnić puste bez przełączania całego opisu w tryb edycji.
- KA-02 — Zapisana zmiana jest widoczna w opisie, podlega [historii wersji](../UC-005-historia-opisu/spec.md) i uruchamia [eksport](../UC-004-eksport-zmian/spec.md).

- KA-03 — Kliknięcie wartości tekstowej lub kreski pustego pola zamienia ją na aktywny edytor w tym samym miejscu. Enter zapisuje, Esc anuluje. Shift+Enter w polu wielowierszowym dodaje nowy wiersz.
- KA-04 — Tab zapisuje i otwiera następne edytowalne pole tekstowe według kolejności karty. Po ostatnim kończy edycję. Przejście przez puste pole bez zmiany zachowuje historię. Błąd zapisu pozostawia szkic.

- KA-05 — Po wybraniu innego typu użytkownik zapisuje zmianę. Pola odpowiadające sobie według schematu Zotero zachowują wartości, pozostałe niepuste wartości trafiają do pola Dodatkowe. Nieobsługiwana rola twórcy przechodzi na współtwórcę, a poprzednia rola pozostaje opisana w Dodatkowych. Historia pozwala odtworzyć pierwotny zapis.

- KA-06 — Kliknięcie twórcy otwiera edycję pod tytułem. Każda osoba ma podpisane pola Imiona, Nazwisko i Rola. Wpis jednopólkowy można ręcznie rozdzielić. Zapis zachowuje kolejność twórców, a Anuluj porzuca szkic.
KA-07 — Karta odczytuje nazwane pola z Dodatkowych, pozwala dodawać pola z całego schematu oraz zapisywać je zgodnie z typem Zotero. Notatki, niejednoznaczne etykiety i sprzeczne wartości pozostają dostępne. Edycja, zmiana typu i ponowny import zachowują dane.

KA-08 — Przy wielokrotnym zaznaczeniu edycja pola na karcie przygotowuje wspólną wartość. Monit pokazuje pole, wartość i liczbę zmienianych opisów. Anulowanie zachowuje dane. Zapis obejmuje jedno pole w każdym opisie, pomija zgodne wartości i jest atomowy. Zmiana zaznaczenia unieważnia podsumowanie.

KA-09 — W polu serii, publikacji, miejsca wydania, wydawcy lub języka wpisz fragment nazwy użytej w bibliotece. Podpowiedzi miejsca, wydawcy i języka pochodzą z odpowiedniego pola w opisach poza koszem. Strzałki góra i dół podświetlają pasujące nazwy, Enter przyjmuje wybraną. Można zachować własny tekst.

KA-10 — Po edycji pola dwóch zaznaczonych opisów pierwszy Enter otwiera podsumowanie, kolejny zatwierdza. Przytrzymanie klawisza i puste podsumowanie nie powodują zapisu.

Tekstowe pole edycji udostępnia swoją nazwę narzędziom dostępności, a powiązane przyciski potwierdzenia i anulowania mają wspólny rozmiar. Obowiązuje [wspólne kryterium KA-16](../../spec.md).

KA-11 — Po otwarciu listy Dodaj pole można od razu pisać. Lista pokazuje dostępne pola, których wyświetlana nazwa zaczyna się od wpisanego tekstu, bez rozróżniania wielkości liter. Pusty wpis przywraca pełną listę. Ponowne otwarcie zaczyna się z pustym wpisem.

KA-12 — Przy polu ISBN w inspektorze każdy poprawny numer ma osobny odsyłacz do wyszukiwania w WorldCat.

KA-13 — W inspektorze książki import opisu po ISBN korzysta z BN. WorldCat jest dostępny przez odsyłacz w przeglądarce.

KA-14 — Biblioteka Narodowa jest dostępna bez konfiguracji klucza. Propozycja wydania wymaga zgodnego ISBN w polu MARC 020a.

KA-15 — Przy edytowalnej książce po lewej znajduje się Pobierz opis z BN, a bezpośrednio po prawej przycisk Szukaj w WorldCat otwierający wskazany ISBN w przeglądarce. Oba przyciski mają wspólną szerokość.

KA-16 — Kliknięcie „Rozdziel na imiona i nazwisko” przy jednopólkowym twórcy od razu przypisuje ostatni człon nazwy do pola Nazwisko, a pozostałe człony do pola Imiona (dla pojedynczego członu trafia on do pola Nazwisko przy pustym polu Imiona). Przy polach Imiona i Nazwisko znajduje się przycisk z ikonką zamiany, który odwraca podział: pierwszy człon ustawia jako Nazwisko, a pozostałe jako Imiona; ponowne kliknięcie wraca do podziału z ostatnim członem jako Nazwisko. Przycisk ma dostępną nazwę i podpowiedź po polsku.

KA-17 — W otwartej liście „Dodaj pole…” strzałki góra i dół przesuwają podświetlenie po widocznych pasujących polach bez utraty fokusu pola filtra, a zmiana wpisanego prefiksu ustawia podświetlenie na pierwszym dopasowaniu. Naciśnięcie Enter zamyka listę i od razu otwiera aktywną edycję wybranego pola z fokusem gotowym do pisania; przy braku dopasowań Enter pozostawia listę otwartą.

KA-18 — Ustawienia (`settings.json`) przechowują zestaw widocznych pól osobno dla każdego typu dokumentu, domyślnie odpowiadający dotychczas wyświetlanym polom danego typu. Po lewej stronie etykiety każdego pola w sekcji Metadane widoczna jest kłódka: zamknięta oznacza pole przypięte na stałe dla bieżącego typu dokumentu, otwarta oznacza pole tymczasowe. Zamknięcie kłódki przy polu (również dopiero dodanym przez „Dodaj pole…”) dopisuje je na stałe do ustawień tego typu; otwarcie kłódki usuwa je z ustawień tego typu i ukrywa puste pola oraz `dateAdded`/`dateModified` (przy zachowaniu widoczności niepustych danych bibliograficznych konkretnego rekordu z otwartą kłódką). Ukryte pola można ponownie wybrać w „Dodaj pole…”. Zmiany przetrwają restart aplikacji.
