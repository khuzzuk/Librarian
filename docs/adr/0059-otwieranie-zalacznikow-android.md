# ADR-0059 — Otwieranie załączników na Androidzie

Status — przyjęty na podstawie prośby właściciela.

PDF obsługuje dotychczasowy czytnik. Pozostałe formaty obsługuje aplikacja wybrana przez system na podstawie typu MIME i intencji ACTION_VIEW. FileProvider udostępnia konkretny plik z osobnego prywatnego katalogu załączników z czasowym prawem odczytu. Publiczny katalog pobierania wymagałby obsługi zmian dokonanych poza aplikacją. Dotychczasowe kopie PDF i ich zakładki zachowują swoje nazwy.

[Plan obsługi materiałów](../features/F-004-biblioteka-mobilna/cases/UC-001-czytanie-na-androidzie/plan.md)
