# ADR-0054 — Biblioteka na Androidzie
Status — przyjęty, 2026-12-08.

Właściciel wskazał Android i jednokierunkowy dostęp do bibliografii. Windows publikuje wersjonowany indeks JSON w głównym folderze Librarian po synchronizacji materiałów. Względne ścieżki pod Katalog odpowiadają strukturze istniejącej kopii. Oddzielny indeks ogranicza pobieranie przy przeglądaniu i pozwala używać lokalnych reguł wyboru materiału w Rust. Kopia całej bazy ujawniałaby również historię operacji.

Adapter Android korzysta z platformowych widoków, PdfRenderer i usług Google przez Javę. Klienci Android i Windows należą do jednego projektu OAuth z zakresem drive.file. Interfejs telefonu udostępnia wyłącznie odczyt. W porównaniu z serwerem pośrednim bezpośredni odczyt pozwala korzystać z biblioteki przy wyłączonym komputerze.

[Publikowanie](../features/F-003-kopia-katalogu/cases/UC-002-publikacja-bibliografii/plan.md) · [Android](../features/F-004-biblioteka-mobilna/plan.md)
