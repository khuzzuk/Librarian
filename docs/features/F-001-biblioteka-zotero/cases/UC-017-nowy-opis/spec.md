# UC-017 — Specyfikacja tworzenia opisu

[Intencja](intent.md)

Użytkownik rozpoczyna nowy opis, wprowadza metadane i zapisuje publikację.

- KA-01 — Zapisana publikacja jest dostępna lokalnie do przeglądania i edycji.
- KA-02 — Po udanym eksporcie w bibliotece osobistej Zotero istnieje jedna odpowiadająca jej pozycja. Przy braku sieci obowiązują [reguły eksportu offline](../UC-004-eksport-zmian/spec.md).

- KA-03 — Do zapisu wystarczą wybrany typ publikacji i niepusty tytuł. Brak któregokolwiek z nich blokuje zapis.
- KA-04 — Opis utworzony w aktywnej kolekcji otrzymuje bezpośrednie przypisanie do niej. Utworzony z widoku „bez kolekcji” pozostaje bez przypisania.
- KA-05 — Program sam wpisuje kolejny czterocyfrowy numer do pola „Miejsce w archiwum”, zachowując zera wiodące. Przy polu dyskretnie oznacza automatyczne nadanie. Wartością pola wysyłaną do Zotero są wyłącznie cyfry.

  Dla typów bez tego pola program zapisuje numer na początku abstraktu i wskazuje to miejsce w formularzu. Zasada dotyczy również tworzenia opisu dla istniejących materiałów. [ADR-0024](../../../../adr/0024-numer-w-abstrakcie.md)

- KA-06 — Numeracja rośnie ponad najwyższy numer opisu. Przy opisach 0001 i 0003 oraz wolnym numerze 0004 program wpisuje 0004.
- KA-07 — Numer rozpoznanego materiału na dysku jest zajęty także wtedy, gdy brakuje odpowiadającego mu opisu. Program zgłasza błąd wskazujący numer i materiał.
- KA-08 — Przed pierwszym zapisem automatycznie nadany numer jest tylko do odczytu.

- KA-09 — Po zgłoszeniu materiału bez opisu program pomija zajęty numer i kontynuuje tworzenie z kolejnym wolnym numerem. Przy zajętym 0004 i wolnym 0005 wpisuje 0005.

- KA-10 — Numer pozycji w koszu pozostaje zajęty także przy braku materiału na dysku.

- KA-11 — Numer po trwale usuniętej publikacji pozostaje zajęty niezależnie od obecności plików w archiwum.

- KA-12 — Lista wyboru obejmuje wszystkie typy bibliograficzne dostarczonego schematu Zotero. Karta udostępnia właściwy komplet pól tekstowych i ról twórców offline.

- KA-13 — Po utworzeniu opisu okno wskazuje nowy wiersz jako jedyne zaznaczenie, przewija do niego tabelę i otwiera kartę, także gdy dotychczasowe kryteria ukryłyby rekord. Przyciski „Zapisz” i „Anuluj” zajmują równą wysokość i szerokość.
