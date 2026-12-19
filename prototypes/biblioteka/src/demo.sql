INSERT INTO collection VALUES ('K','Metody badawcze',NULL),('P','Bibliografia','K'),('E','Do przeczytania','K');
INSERT INTO publication VALUES
('A','Warsztat bibliografa','2024','Książka','2026-10-12'),
('B','Reading across collections','2025','Artykuł w czasopiśmie','2026-11-02'),
('C','Indeksy rzeczowe','2022','Rozdział książki','2026-08-03');
INSERT INTO membership VALUES ('A','K'),('A','P'),('B','K');
INSERT INTO detail VALUES
('A',1,'Autorka','Ewa Maj'),('A',2,'Wydawnictwo','Oficyna Próbna'),('A',3,'ISBN',''),('A',4,'Tagi','bibliografia, metody'),
('B',1,'Autor','Jan Lis'),('B',2,'Czasopismo','Studia Przykładowe'),('B',3,'Tom','12'),('B',4,'Tagi','metody'),
('C',1,'Autorka','Anna Kot'),('C',2,'Tytuł książki','Porządek zbiorów'),('C',3,'Tagi','');
