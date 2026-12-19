# Specyfikacja UC-002

KA-05. Pole files zawiera ścieżkę i sha256 każdego powiązanego zwykłego pliku. Pole pdfs pozostaje zgodne z Androidem. Oba tryby eksportu współdzielą zapis sum.

KA-03. Każdy aktywny opis zachowuje dotychczasowe pola indeksu v1, datę dodania, pełny lokalny rekord Zotero z polami dowolnego typu, przynależność do kolekcji i powiązanie tekstu z książką. Indeks zawiera słownik kolekcji z ich hierarchią. Dla starszego opisu bez rekordu Zotero pozostają wszystkie lokalne pola i szczegóły, a `zotero` przyjmuje null.

KA-04. Zwykła synchronizacja wysyła pełny indeks po materiałach. Menu kontekstowe ikony Drive udostępnia osobną akcję publikacji wyłącznie JSON, również przy niewybranym Katalogu. W tym trybie PDF-y wymagają wcześniejszej synchronizacji materiałów.

KA-01. Po skopiowaniu Katalogu Windows tworzy lub aktualizuje Librarian/bibliografia.json. Indeks zawiera aktywne publikacje, tytuł, rok, typ, szczegóły bibliograficzne i ścieżki PDF względem Katalogu. Konflikt materiału pozostawia pustą listę PDF. Publikacja indeksu i potwierdzenie sumy poprzedzają komunikat powodzenia.

KA-02. Błąd kopiowania materiału zatrzymuje publikację nowego indeksu. Powtórzenie używa istniejącego pliku i pomija identyczną zawartość.

KA-06. Indeks `bibliografia.json` zachowuje `version: 1` oraz pola `publications` (wyłącznie aktywne opisy) i `collections` zgodne z aplikacją Android, a dodatkowo zawiera opcjonalne sekcje pełnego stanu Librariana: `tag_tree`, `tag_colors`, `columns` (`order`, `visibility`), `trash`, `shared_material_pairs`, `distinct_pairs`, `distinct_tags`, `reserved_numbers`, `history` oraz `visible_fields` (jeśli skonfigurowane).
