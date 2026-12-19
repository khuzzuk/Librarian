# UC-024 — Start offline

[Intencja](intent.md)

- KA-01 — Po pierwszym uruchomieniu bez internetu użytkownik może otworzyć pustą bibliotekę bez połączenia konta i wskazania katalogu.
- KA-02 — Po ponownym otwarciu tej biblioteki użytkownik może wrócić do konfiguracji konta i katalogu.

- KA-03 — Udane pierwsze połączenie z osobistym kontem automatycznie rozpoczyna pobieranie opisów i eksport zmian lokalnych, bez dodatkowego zatwierdzania podsumowania.
- KA-04 — Gdy lokalna publikacja i inna publikacja na koncie mają ten sam numer katalogowy, program zachowuje oba opisy, wstrzymuje wysyłkę konfliktowej pozycji i zgłasza konflikt w „Do poprawienia”. Pozostałe pozycje synchronizują się dalej.

W aktualnym wydaniu ikona synchronizacji jest nieaktywna. Pauza obejmuje harmonogram, ręczne odświeżanie i automatyczne wznowienie importu. Lokalne zmiany zachowują kolejkę.
