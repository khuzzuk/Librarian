# Plan UC-001

- [x] KA-14. Test `persists_and_reads_only_changed_content` sprawdził pierwszy odczyt, użycie zapisanej sumy po otwarciu nowego połączenia i ponowne haszowanie po zmianie treści o tej samej długości. Test planowania potwierdził porównanie z odpowiedzią Drive. [ADR-0056](../../../../adr/0056-sumy-materialow.md)

- [x] KA-13. Test planowania sprawdził dwa przeanalizowane pliki i jeden w kolejce. Test na lokalnym serwerze potwierdził, że etap, HTTP 403 oraz opis odmowy docierają do komunikatu błędu. Formatowanie prawidłowe, 171 testów zaliczonych, 10 pominiętych. EXE wdrożony na A: i zweryfikowany przez SHA-256. Wyniku wcześniejszej synchronizacji użytkownika nie odtworzono.

- [x] KA-12. Test okna sprawdził najechanie na pasek i odczyt podpowiedzi. Test `tooltip_tracks_session_across_files_retries_and_idle_time` potwierdził zmianę ścieżki, brak podwójnego zliczania, obie prędkości i spadek do zera podczas przerwy. Każde uruchomienie tworzy nowy licznik. Formatowanie prawidłowe, 170 testów zaliczonych, 10 pominiętych. Zweryfikowano SHA-256 wdrożonego EXE.

- [x] KA-11. Test `percent_is_centered_in_bar_during_job_only` sprawdził brak wypełnienia przy 0%, szerokość turkusowego fragmentu przy 37% i 100% oraz położenie napisu. Formatowanie poprawne, 169 testów zaliczonych, 10 pominiętych. Wdrożono wydanie Windows na A: i potwierdzono zgodność SHA-256 z kompilacją release.

- [x] KA-09. Test kliknięcia ikony z pustym profilem i testową rejestracją wydawcy rozpoczął OAuth i pokazał „Anuluj logowanie”. Wybór pliku pozostał osobnym poleceniem. Formatowanie poprawne, 170 testów zaliczonych, 10 pominiętych. Wdrożenie na A: zweryfikowane SHA-256. W instalacji brak rejestracji wydawcy, więc logowanie na rzeczywistym koncie pozostaje do odbioru po jej dostarczeniu.

- [x] KA-07. Testy sprawdziły obecność opcji importu, poprawny profil desktopowy oraz odrzucenie danych klienta webowego i uszkodzonego sekretu. Formatowanie i kompilacja release przeszły. Cargo z ExifTool w PATH: 168 zaliczonych, 10 pominiętych. Sprawdzono sumy wdrożonego programu i rclone na A:. [ADR-0052](../../../../adr/0052-klient-oauth-drive.md)
- [ ] KA-07. Próbę przekierowania z fikcyjnym klientem zatrzymał zajęty lokalny port autoryzacji 53682. Odbiór logowania i transferu wymaga zwolnienia portu oraz klienta OAuth z projektu Google.

- [x] KA-06. Test okna potwierdził przycisk połączenia, test konfiguracji rozróżnił nowe połączenie, zapisany Drive i zajętą nazwę. W izolowanym profilu rclone sprawdzono przekierowanie do accounts.google.com z zakresem drive.file i przerwano proces przed zgodą użytkownika. Formatowanie oraz pełny zestaw Cargo przeszły (167 zaliczonych, 10 pominiętych). Zweryfikowano SHA-256 wydania w A:/2/Librarian. Pełne logowanie, anulowanie z menu i ponowne połączenie na koncie Google pozostają do odbioru ręcznego.

- [x] KA-05. Test okna znalazł ikonę jako przycisk „Google Drive” w drzewie dostępności i otworzył menu kliknięciem. Test paska potwierdził wyśrodkowane 37% i ukrycie po zakończeniu. Lokalna kopia 4 MiB przez rclone 1.70.3 z limitem 1 MiB/s dała kolejno 25%, 50%, 75% i 100%. Formatowanie i kompilacja release przeszły. Po ponowieniu testu metadanych PDF w pełnym zestawie z dwoma wątkami zaliczono 166 testów, 10 pominięto.

- [x] KA-04. Test `drive_button_opens_beside_materials_before_and_after_catalog_selection` potwierdził przy szerokości 840 punktów położenie przycisku, otwarcie menu kliknięciem, instrukcję przed wyborem Katalogu, ustawienie kopii po wyborze i komunikat w demonstracji. Formatowanie i kompilacja release przeszły. Pełny zestaw Cargo z ExifTool w PATH zakończył się wynikiem 165 zaliczonych, 10 pominiętych.

- [x] KA-01. Zweryfikowano rclone 1.70.3 na dwóch tymczasowych folderach. Wykonano dwa przebiegi `copy --checksum --create-empty-src-dirs`. Drugi zaktualizował TXT w podfolderze mimo tej samej długości, zachował kopię usuniętego PDF i pozostawił plik obecny tylko u celu poza źródłem. Test Rust sprawdza argumenty i kierunek.
- [x] KA-02. Powiązano zgodę i harmonogram z Katalogiem. Testy obejmują zapis i odczyt ścieżki w settings.json oraz pominięcie innego Katalogu po uruchomieniu.
- [x] KA-03. Obsłużono błędy i ponowienie. Sprawdzono rzeczywisty format odpowiedzi `listremotes --long` przy testowej konfiguracji typu drive. Przeszły formatowanie, kompilacja release i pełny zestaw Cargo z ExifTool w PATH (164 zaliczone, 10 pominiętych).
- [ ] E2E-01–03 na autoryzowanym koncie Google, w tym ponowienie po utracie sieci i obserwacja drugiego automatycznego przebiegu, pozostają do odbioru.

Scenariusze do odbioru na koncie Google zawiera [specyfikacja](spec.md). Decyzja techniczna w [ADR-0051](../../../../adr/0051-kopia-drive.md).

- [x] Sprawdzono lokalny callback OAuth z kontrolą state, migrację prywatnego profilu, stronicowanie, zachowanie pliku tylko w chmurze, wybór istniejącego ID, wznowienie od potwierdzonego bajtu i procent na pasku. Formatowanie poprawne; 170 testów zaliczonych, 10 pominiętych. Wdrożono wydanie bez klienta rclone do A:/2/Librarian, SHA-256 EXE 7579a62bf2e7ded21355396d5938991bb19bb5166b758814313b284e8f6a74a2. Logowanie i transfer na rzeczywistym koncie pozostają do odbioru z rejestracją OAuth Google. [ADR-0053](../../../../adr/0053-natywny-google-drive.md)

- [x] KA-10. Test kliknięcia ikony w oknie bez rejestracji sprawdził komunikat zamiast menu. Formatowanie poprawne, 169 testów zaliczonych, 10 pominiętych. EXE wdrożony na A: ma SHA-256 2d188849a76e873ae7d5ec4d96e870cc2c331ba7eac42d4265635369ae3ea27a. Brak pliku JSON w instalacji; odbiór kopii na rzeczywistym koncie po dodaniu rejestracji i zgodzie użytkownika.
