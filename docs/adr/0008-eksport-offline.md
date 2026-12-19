# ADR-0008 — Trwały zapis oczekującego eksportu

Status — zastąpiony przez [ADR-0063](0063-usuniecie-zotero.md)

Zapis wymagający dostępu do sieci oraz eksport ponawiany ręcznie nie realizują uzgodnionego przebiegu pracy offline. Program utrwala lokalny opis wraz z informacją potrzebną do wznowienia wysyłki. Po odzyskaniu połączenia automatycznie ponawia oczekujący eksport do biblioteki osobistej. Ponowienie po utracie potwierdzenia musi zachować tożsamość publikacji. Przy konkurencyjnej edycji obowiązuje [wybór nowszego opisu](0004-nowsza-wersja-opisu.md).

Wybór technologii zapisu pozostaje otwarty. [Plan eksportu](../features/F-001-biblioteka-zotero/cases/UC-004-eksport-zmian/plan.md) · [Plan tworzenia opisów](../features/F-001-biblioteka-zotero/cases/UC-017-nowy-opis/plan.md)
