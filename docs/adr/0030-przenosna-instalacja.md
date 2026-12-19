# 0030. Przenośny Librarian i lokalny silnik

Przyjęta na życzenie użytkownika. Folder Data obok EXE zawiera bazę, ustawienia i pliki modelu. Zamiast wymagania osobnej usługi Ollama dystrybucja dostarcza llama.cpp z Vulkanem oraz Poppler. Silnik ładuje wyłącznie lokalny GGUF, na czas analizy. Przypięte pliki modelu pobierane są po HTTPS ze sprawdzeniem SHA-256. Dotychczasowy profil zostaje skopiowany migawką SQLite; ścieżka katalogu materiałów pozostaje ważna.
