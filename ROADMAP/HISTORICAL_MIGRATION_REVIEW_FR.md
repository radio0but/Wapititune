# Première migration ITL historique : chemins Windows vers Linux, sans écriture

Dans Wapititune, ouvrez une **copie stable** du fichier iTunes Library.itl (ou du dossier iTunes) en lecture seule, sans remplir les champs de chemin. Les listes et métadonnées sont consultables même si aucune musique n’est accessible. Ne changez rien à la bibliothèque de la VM.

Dans **Fichier → Bibliothèque → Migration ITL historique (lecture seule)**, l’aperçu sans règle affiche les lecteurs et partages détectés, avec leurs nombres de références. Ajoutez une règle par préfixe connu, p. ex. C:/Users/Papa/Music → /mnt/music et //server/share → /mnt/share. Aucun choix automatique de destination. Utilisez les échantillons et les boutons de copie pour vérifier. Le préfixe le plus précis est prioritaire, et deux règles contradictoires bloquent l’ouverture. La présence/taille ne prouve pas l’identité du contenu.

Une règle dont certains fichiers proposés sont introuvables, non réguliers, liés/non canoniques, de taille divergente, ou en conflit est refusée dans cette migration ; elle ne peut pas écraser une référence locale actuellement accessible. Retirez cette règle ou sélectionnez un préfixe plus précis à vérifier. Les autres lecteurs non associés restent inchangés. Fermer conserve toujours la consultation originale en lecture seule. Une fois l’aperçu entièrement valide, cochez la confirmation et ouvrez le nouvel index associé ; source, ID/PID, listes et références d’origine restent intacts. Cet index est un cache local privé en lecture seule, pas un catalogue maître. Aucune musique n’est copiée, l’analyse ne lit pas les octets audio. Si le déplacement de fichiers change après l’aperçu, la revalidation refuse l’ouverture. Pour une nouvelle revue de chemins, rouvrez d’abord le fichier ITL sans association.

## Recette de vérification Qt (synthétique, hors ligne)

Générer une bibliothèque historique via tests/synthetic_itl.py (titres/IDs fictifs, A–B–A), contenant C:/Music/A.wav, D:/Music/B.wav, //srv/share/C.wav ; fabriquer uniquement des fichiers stat de taille attendue dans une arborescence de test, sans médias personnels. Démarrer le binaire Qt dans un namespace isolé, avec HOME/XDG cache/config temporaires, sans réseau/USB/audio, QT_QPA_PLATFORM=offscreen ou bureau virtuel privé. Ouvrir le fichier sans règle ; vérifier les trois groupes. Ajouter les règles une par une. Un fichier absent doit empêcher le bouton Ouvrir l’index associé ; supprimer sa règle et constater une référence legacy non associée. Vérifier collision et règles contradictoires, puis les retirer. Modifier une cible après l’aperçu : confirmation refuse la révision. Refaire l’aperçu, cocher confirmation, ouvrir. Vérifier les deux références valides, la troisième original URI, les PID/ID et la liste A–B–A, cache 0400, SHA256 source inchangé. Ne pas tenter de lecture des fichiers stat fictifs. Les tests Rust vérifient ces invariants (tests/itl.rs). Le test Qt synthétique `python3 qt-desktop/tests/historical_migration.py` est également passé (sortie 0) dans un namespace isolé, avec les cinq cas bloqués/refusés/confirmés et la vérification exacte des fichiers et de l’ordre.

Ce flux est local à Linux ; ce n’est pas une synchronisation iPod/iPad ni une preuve de récupération des appareils Apple. Conserver iTunes VM.

## Contrôle structurel d’une copie ITL ancienne

La provenance d’une bibliothèque ancienne ne prouve pas que son fichier actuel est intact. La lecture directe reste limitée à l’enveloppe 12.10.11.2 vérifiée ; une autre version est au mieux diagnostiquée par `probe-itl`, sans création d’index. Pour cette enveloppe, le nombre de sections MSDH déclaré doit correspondre aux sections réellement lues, et les sections principales de morceaux et de listes doivent être présentes. Une bibliothèque vide correctement structurée reste valide. Le parseur refuse aussi un compteur trop faible lorsqu’un enregistrement frère ou un champ de métadonnées connu et correctement encadré reste à lire ; il ne transforme plus cette corruption en index partiel. Le cache dérivé utilise une nouvelle clé de version : les anciens index ne sont pas réutilisés comme autorité directe.

Vérification synthétique : 36 cas déterministes (108 appels CLI bornés), aucune panique, interruption ou modification de source, et aucun index pour les refus. Les cinq copies de laboratoire (iTunes vide, médias mixtes, livre audio, dossier contrôlé et liste intelligente contrôlée) ont été relues avec identités et ordre de projection identiques entre import et consultation directe. Les anciennes tolérances de remplissage et de données résiduelles après le flux compressé n’ont pas été resserrées ; ce test n’est pas une certification de toute variante d’ITL, d’un fichier personnel ou de la compatibilité des appareils Apple.

### Ouverture refusée : choix sans modification

La fenêtre d'ouverture directe distingue l'en-tête d'une version non vérifiée (la version numérique indiquée dans le fichier est affichée, pas un résultat de déchiffrement), l'en-tête non reconnu/incomplet et la structure non reconnue de la version vérifiée 12.10.11.2. Annuler conserve la bibliothèque déjà ouverte. Le choix explicite « Choisir un XML… » ouvre seulement le sélecteur de l'importeur XML existant ; il ne convertit rien automatiquement. Exporter la bibliothèque depuis iTunes (Fichier → Bibliothèque → Exporter la bibliothèque), en conservant la VM et l'ITL originaux. Les autres erreurs d'accès, de cache ou de mappage gardent leur diagnostic ordinaire. Un import XML reste un catalogue distinct, pas un remplacement natif ni une validation de la synchronisation.

### Chemins relatifs et dossier original distinct

Un chemin relatif brut dans un ITL n'est pas une référence à la racine
Linux ni au dossier de la nouvelle copie. Sa chaîne originale est conservée
et il reste non lisible sans association explicite. Dans l'aperçu de migration,
la règle spéciale « . » désigne le dossier d'origine choisi par la personne
(p. ex. le dossier iTunes de l'ancien disque, qui contient iTunes Media).
Elle ne doit jamais désigner automatiquement le nouveau dossier Wapititune.
Les références relatives simples utilisent des composants exacts (majuscules
et caractères Unicode conservés ; pour un chemin brut, « %20 » est littéral,
alors que dans une véritable URI file://, l'échappement est décodé).
Les chemins traversant « .. », relatifs à un lecteur Windows sans racine,
ou ambigus restent non associés. Aucune recherche des fichiers perdus ni
lecture audio. Une association relative doit aboutir à un fichier régulier
local sans lien symbolique ni différence de taille connue. Le cache format
v6 reconstruit les anciennes projections erronées au lieu de les réutiliser.

Le nouveau test synthétique ouvre une copie déplacée dans un autre dossier,
avec deux fichiers portant des accents et pourcentages, et vérifie que la
règle « . » vise explicitement le dossier original, pas le nouveau dossier.
Il conserve les chaînes originales, refuse le chemin traversant et un lien
hors racine, ne publie pas d'index pour la nouvelle association dangereuse,
et ne modifie aucun fichier source. Un deuxième test sur une bibliothèque
indépendante générée et déjà compatible vérifie que la copie ITL détenue dans
un dossier distinct conserve exactement les deux références absolues
externes et les octets des sources, sans duplication des médias.

Important : la création de copie ITL modifiable actuelle est une adoption
d'un graphe indépendant compatible avec le constructeur, pas une conversion
générique d'un ancien fichier Apple. Les associations Windows/UNC/relatives
restent dans l'index de consultation (les règles doivent être conservées ou
réappliquées lors d'une ouverture directe par nom). Elles ne réécrivent pas
les chemins binaires. Une bibliothèque Apple authentique et ancienne doit
d'abord être lue à partir d'une copie et comparée à son export XML de même
révision. Une conversion vers un nouveau maître ITL avec nouvelles références
Linux absolues, préservation explicite des PID, métadonnées, dossiers et
occurrences et contrôle des champs non représentables reste à valider;
aucune conversion automatique ou garantie de compatibilité historique.
