# Konto testowe do pierwszego importu

Do powtarzalnego odbioru zapisu używamy symulatora. W katalogu `prototypes/biblioteka` polecenie `cargo test` wykonuje próby eksportu, konfliktów i utraty odpowiedzi na tymczasowej bibliotece. Poniższe kroki służą osobnej próbie na rzeczywistym koncie.

1. Zarejestruj oddzielne konto przez [formularz Zotero](https://www.zotero.org/user/register) i zaloguj się do biblioteki internetowej na tym koncie.
2. W bibliotece osobistej utwórz kolekcję „Metody badawcze”, a w niej podkolekcje „Bibliografia” i „Do przeczytania”. Tę ostatnią zostaw pustą.
3. Dodaj książkę „Warsztat bibliografa” z autorką Ewą Maj i tagami „bibliografia” oraz „metody”. Przypisz ten sam opis do „Metody badawcze” i „Bibliografia”. Dodaj artykuł „Reading across collections” tylko do „Metody badawcze”. Dodaj rozdział „Indeksy rzeczowe” bez kolekcji. Jeżeli używasz klienta desktopowego Zotero, po synchronizacji potwierdź obecność tych trzech opisów w bibliotece internetowej.
4. W ustawieniach konta [utwórz prywatny klucz API](https://www.zotero.org/settings/keys/new) o nazwie „Librarian — test importu”. Włącz odczyt biblioteki osobistej („Allow library access”). Do pierwszego importu wystarczy odczyt. Dostęp do grup, notatek i zapis pozostaw wyłączone. Osobną próbę eksportu wykonamy później z uprawnieniami zapisu na koncie testowym.
5. Z katalogu repozytorium wykonaj `cargo run --manifest-path prototypes/biblioteka/Cargo.toml`. Uruchomienie z `--demo` służy wyłącznie do przeglądania osobnego wzorca. W pustej bibliotece wklej klucz do maskowanego pola „Klucz API Zotero” i wybierz **Połącz i importuj**. Aplikacja sama ustala identyfikator konta. Klucz podajesz lokalnie w oknie programu i po połączeniu aplikacja zapisuje go w Menedżerze poświadczeń Windows.
6. W podsumowaniu oczekuj trzech zaimportowanych opisów i zera pominiętych. Sprawdź dwa wiersze w „Metody badawcze”, jeden w „Bibliografia”, pustą podkolekcję i rozdział w „bez kolekcji”. Wybierz książkę i porównaj autorkę oraz oba tagi. Zamknij aplikację i otwórz ją offline. Podsumowanie i opisy powinny być dostępne.

Uszkodzony rekord jest sprawdzany na kontrolowanej odpowiedzi HTTP w teście Rust. Pozostawienie pustego opcjonalnego pola bibliograficznego jest prawidłowe. Pliki PDF nie są potrzebne do tej próby.

Pierwszy import jest jednorazowy dla lokalnej bazy szkicu. Zakończenie próby można potwierdzić w [planie UC-001](features/F-001-biblioteka-zotero/cases/UC-001-import/plan.md). Dostęp klucza można cofnąć w [ustawieniach Zotero](https://www.zotero.org/settings/keys).
