# 0026. Zgoda na wspólny materiał

Status przyjęta na podstawie decyzji użytkownika.

Dwa różne opisy mogą celowo prowadzić do jednego materiału. Wyłączenie kontroli całego numeru ukryłoby pomyłkę przy dodaniu trzeciej publikacji. W SQLite przechowujemy zgodę dla numeru i uporządkowanej pary identyfikatorów. Powiązanie z oznaczeniem różnych publikacji pozwala cofnąć całą decyzję. Decyzja jest lokalna.
