# ADR-0045 — Pełny opis bibliograficzny w PDF

Status — przyjęty na podstawie żądania pełnego zapisu, pierwszeństwa książki i obsługi wielu plików. Zastępuje [ADR-0036](0036-zapis-metadanych-pdf.md).

Słownik Info obejmuje część opisu. Mapowanie każdego pola na osobną właściwość standardową XMP nie zapewnia zachowania wszystkich typów publikacji i ról osób. ExifTool zapisuje wspólne właściwości oraz pełny rekord bibliograficzny JSON w polu Record przestrzeni XMP Librarian. Rekord obejmuje wszystkie zapisane pola opisu wybranego źródła, również identyfikatory kolekcji i powiązania obecne w rekordzie. Własne pole wymaga obsługi tego formatu przez program odczytujący.

Zapis pojedynczy i grupowy korzystają z kopii roboczej, weryfikacji odczytu i zastąpienia pojedynczego PDF-u. Powiązana książka dostarcza metadanych rozdziału. Grupa uzgadnia źródło raz na ścieżkę i raportuje wynik każdego pliku.

[Plan zapisu](../features/F-001-biblioteka-zotero/cases/UC-037-metadane-pdf/plan.md)
