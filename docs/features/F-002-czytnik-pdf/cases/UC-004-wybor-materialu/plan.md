# UC-004 — Plan wyboru materiału

[Specyfikacja](spec.md) · [Dopasowanie](../UC-002-dopasowanie/plan.md) · [Numer katalogowy](../../../../adr/0007-numer-katalogowy.md)

- [x] Powiązać dwuklik w wiersz z listą dopasowanych materiałów i obsłużyć wybór według typu.
- [ ] KA-01 — Przygotować 0001.pdf, 0001a.pdf, 0001.docx i katalog 0001. Kliknąć dwukrotnie wiersz i porównać listę z zestawem.
- [ ] KA-02 — Wybrać kolejno drugi PDF, dokument i katalog. Sprawdzić nazwę otwartego materiału oraz aplikację obsługującą każdy wybór.

- [ ] KA-03 — Powtórzyć dwuklik dla pojedynczego PDF-u, katalogu i dokumentu innego typu. Sprawdzić bezpośrednie otwarcie odpowiedniego zasobu.
- [ ] KA-04 — Dla poprawnego numeru 0001 i pustego katalogu głównego sprawdzić komunikat o braku materiałów z numerem 0001.

## Wynik sprawdzenia

KA-01–KA-04 — moduł `material_view` obsługuje listę wyboru, jeden plik i pustą listę z numerem. `flat_folder_and_manual_refresh` potwierdził trzy dopasowane zasoby. Dwuklik i otwarcie aplikacji dla każdej kombinacji pozostają do odbioru według powyższych kroków.

Sprawdzić opis obok aktywnego PDF-u oraz materiał bez rekordu.

- [x] KA-05 — selected_pdfs_write_once_and_reader_follows_active_file sprawdził panel opisu rozdziału przy wspólnym PDF-ie, zmianę opisu po przełączeniu na drugi plik i komunikat dla pliku zewnętrznego bez przypisania.
