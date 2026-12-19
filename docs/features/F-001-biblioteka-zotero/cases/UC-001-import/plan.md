# Plan — UC-001 Import opisów

[Specyfikacja](spec.md)

- [x] KA-11 — Test `interrupted_pages_resume_and_bad_record_is_reported_after_reopen` pobrał z lokalnego serwera opisy A, BAD i B oraz wznowił pobieranie po odmowie drugiego żądania. Po ponownym otwarciu bazy tabela zawiera A i B, a podsumowanie wskazuje BAD i błędne pole. Sprawdzono dane zasilające widoki. Odbiór okna na koncie testowym pozostaje otwarty.

W prototypie działa odczyt przez API v3, trwały bufor stron przypisanych do wersji biblioteki i transakcyjny zapis poprawnych pozycji oraz błędów. Test `storage_failure_rolls_back_valid_records_and_issues` potwierdza wycofanie całej publikacji wyników przy błędzie SQLite. [Przygotowanie konta i odbiór](../../../../konto-testowe-zotero.md).

Regresja HTTP 400 przy pobieraniu opisów — API Zotero odrzuca wielokrotne wystąpienie parametru `itemType`. Import wysyła jeden filtr `-attachment || note || annotation`. Na publicznej bibliotece poprzednie żądanie zwróciło 400, a poprawione 200. Test wznowienia sprawdza liczbę i zdekodowaną wartość parametrów filtra.

- [x] Uzgodnić źródło importu i zapisać wybór w [ADR-0002](../../../../adr/0002-konto-zotero.md).
- [x] Uzgodnić mapowanie danych i sposób obsługi błędów.
- [x] Wybrać sposób autoryzacji dostępu, zapisać decyzję w ADR i wdrożyć połączenie konta.
- [x] Zaimplementować import według uzgodnionego mapowania.
- [ ] KA-01 — Zaimportować bibliotekę wzorcową i porównać pozycje pojedynczo.
- [ ] KA-02 — Porównać pola i przypisania tagów każdej pozycji ze źródłem.

- [ ] KA-03 — Połączyć program z kontem testowym i uruchomić import bez pliku eksportu.

Przyjęto [trwały zapis SQLite](../../../../adr/0016-lokalna-biblioteka.md). [Decyzja o autoryzacji](../../../../adr/0017-autoryzacja-zotero.md) obejmuje rzeczywisty odczyt i symulowany zapis.

- [ ] KA-04 — Zaimportować bibliotekę z pustą podkolekcją i publikacją przypisaną do dwóch kolekcji. Porównać ścieżki kolekcji i oba przypisania ze źródłem.

- [ ] KA-05 — Na koncie z biblioteką osobistą i grupową zaimportować dane i sprawdzić, że wynik obejmuje wyłącznie pozycje i kolekcje osobiste.

- [ ] KA-06 — Przeprowadzić import w kilku partiach. Sprawdzić moment udostępnienia pobranych pozycji i kompletność listy po ostatniej partii.

- [ ] KA-07 — Importować znany zestaw w kilku partiach. Porównać licznik z liczbą pobranych opisów po każdej partii oraz z pełnym zestawem po zakończeniu.

- [ ] KA-08 — Po zapisaniu 3200 z 5000 opisów odłączyć sieć i przywrócić ją. Sprawdzić samoczynne wznowienie, licznik oraz komplet 5000 różnych pozycji po zakończeniu.
- [ ] KA-09 — Zaimportować zestaw z dwoma opisami o wspólnym numerze. Porównać liczbę opisów i wskazane problemy z zestawem, następnie otworzyć zgłoszenia z podsumowania. Powtórzyć dla biblioteki bez problemów.

- [ ] KA-10 — Zamknąć program w trakcie pobierania kolejnej partii. Uruchomić go offline, przywrócić sieć i porównać licznik oraz pełną listę identyfikatorów ze źródłem, sprawdzając kompletność i brak powtórzeń.

## Weryfikacja implementacji

Test `zotero::tests::interrupted_pages_resume_and_bad_record_is_reported_after_reopen` wznawia zapisane strony, pomija błędny rekord i podaje powód po ponownym otwarciu bazy. Uruchomienie z katalogu projektu Cargo: `cargo test zotero::tests::interrupted_pages_resume_and_bad_record_is_reported_after_reopen`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.
