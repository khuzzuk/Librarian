# 0028. Teksty przypisane do książki

Przyjęta na podstawie decyzji użytkownika. Sam ISBN nie przesądza o roli tekstu. SQLite przechowuje jeden identyfikator książki i wybraną rolę na tekst. Klucze obce usuwają relację po trwałym usunięciu którejkolwiek publikacji. Klucze rekordów pozostają stabilne przy korekcie tytułu. Lokalna rola tekstu historycznego nie wymaga sztucznego typu Zotero.
