# Commande distante locale depuis le téléphone — consentement distinct

Ce mode est différent de l’Aide IA locale avec confirmation dans la fenêtre et de la connexion Sign in with ChatGPT. Il est destiné à un assistant **déjà relié au même ordinateur Linux**, par exemple un Dot piloté depuis le téléphone. Wapititune n’ouvre aucun port réseau et ne contacte pas le téléphone, ChatGPT ou Dot. Le compte ChatGPT n’est pas requis pour ce parcours.

## Autorisation initiale dans Wapititune

1. Ouvrir une bibliothèque ITL détenue et éditable par Wapititune, puis dans Préférences → Aide IA activer l’Aide IA si souhaité. Choisir **Commande distante depuis téléphone…** et lire la portée. Cocher l’autorisation distincte et cliquer Activer. Elle n’est jamais activée automatiquement au démarrage, même avec Aide IA activée dans les préférences.
2. Le bail dure au maximum 2 heures ou 20 demandes. Chaque demande dispose de 5 minutes jusqu’à la confirmation, 128 recherches maximum (100 résultats par page, critères non vides), une seule proposition et une seule création de playlist, au maximum 100 occurrences. La recherche porte sur les métadonnées musicales : titre, artiste, album, genre, durée, identifiant persistant, année, note et nombre d’écoutes si disponibles; aucun chemin de média, audio, écriture de tags, modification/suppression de listes existantes ou appareils. Les ITL historiques non détenus et les catalogues anciens ne sont pas autorisés dans cette première version distante.
3. L’onglet **Distant actif** ouvre directement la boîte de propositions dans la zone principale. Pour voir les détails de l’autorisation ou la révoquer, ouvrir Préférences → Aide IA → Commande distante depuis téléphone. Fermer Wapititune, changer de bibliothèque ou désactiver l’Aide IA invalide le bail. Une nouvelle révision produite par la transaction distante vérifiée dans la même bibliothèque est la seule exception : le bail reste actif pour la prochaine demande, avec la nouvelle révision. Une transaction atomique déjà enregistrée n’est pas annulée rétroactivement.

**Limite d’identité importante :** le noyau confirme que l’appelant est un programme du même UID Linux; il vérifie aussi la capacité éphémère et le nonce/hash de la proposition exacte. Il ne peut pas prouver cryptographiquement que ce programme est exclusivement Dot, ni qu’une confirmation est arrivée sur le téléphone. Un autre programme qui dispose déjà des permissions de votre compte Linux pourrait utiliser cette capacité pendant le bail. Activez le mode seulement si vous faites confiance à votre session et aux programmes qui y ont accès. La confirmation dans la conversation est une responsabilité de l’assistant local; Wapititune ne dispose pas d’un canal authentifié avec le téléphone. Le mode est désactivé par défaut, sans compte, capacité ou autorisation distante permanente.

## Parcours assistant / téléphone

Le Dot doit déjà avoir accès à la machine et au même UID/XDG_RUNTIME_DIR. Ne jamais transmettre la capacité, le nonce ou le jeton de corrélation dans une conversation ou un journal. Ces commandes s’exécutent sur le poste local depuis le dossier source (ou avec le chemin du script installé). L’utilisateur demande une nouvelle liste; il ne faut pas déduire une permission générale de créer d’une simple question de consultation.

```sh
python3 scripts/wapititune-assistant.py remote-list
printf '%s\n' '{"prompt":"Trouve deux artistes fictifs","confirmed":true}' | python3 scripts/wapititune-assistant.py remote-begin SESSION
printf '%s\n' '{"field":"artist","match":"exact","value":"Artiste fictif","limit":100}' | python3 scripts/wapititune-assistant.py search SESSION
# Rechercher d’autres critères ou les pages suivantes grâce aux curseurs liés aux critères.
# Toujours n’utiliser que les alias retournés pour cette demande.
python3 scripts/wapititune-assistant.py propose SESSION < proposition.json
python3 scripts/wapititune-assistant.py remote-status SESSION
```

Le paramètre `SESSION` est le répertoire du bail retourné par `remote-list`. Le champ `session` des données JSON est un identifiant distinct, changé à chaque demande. Une proposition possède exactement les trois champs `session`, `name`, `tracks`. La réception du JSON ne modifie pas le fichier ITL : Qt prépare la revue, vérifie le périmètre et la révision, puis `remote-status` renvoie `reviewed` avec le nom de la liste, les titres ordonnés, `session`, `review_hash` et `nonce`. Aucun de ces jetons n’a besoin d’être montré à l’utilisateur. **Afficher la revue et demander une confirmation explicite dans la conversation du téléphone**, pas un nouveau clic dans Wapititune. Seulement après son accord :

```sh
# confirmation.json est l'objet {session,review_hash,nonce,confirmed:true}
# issu de cette revue exacte, jamais de jetons d'une autre demande.
python3 scripts/wapititune-assistant.py remote-confirm SESSION < confirmation.json
python3 scripts/wapititune-assistant.py remote-status SESSION
```

`pending_commit` signifie que la transaction n’est pas confirmée terminée. Attendre `created` et le reçu (nom, nombre d’occurrences, PID de nouvelle liste), émis après la transaction native et vérification de la nouvelle projection. Ne pas annoncer « créé » sur la seule réception de la proposition ou de la confirmation. Une nouvelle demande nécessite `remote-begin` et une nouvelle confirmation unique; la précédente ne peut être rejouée, même après le commit. Réponse `verification_required` signifie vérifier la bibliothèque sur le poste avant toute nouvelle tentative : ne pas réessayer automatiquement, même si le client a perdu une réponse. Annuler une demande non enregistrée : `remote-cancel SESSION`, avec JSON `{session}` sur stdin. La révocation du bail dans Wapititune est immédiate.

## Architecture et invariants

Socket Unix sous répertoire aléatoire 0700 et capacité/socket mode 0600 dans XDG_RUNTIME_DIR canonique, vérification SO_PEERCRED + capacité par demande; aucune transmission de chemin média ou de secrets. Nouvelle demande crée un périmètre de recherche temporaire et des alias ne valant que pour les résultats effectivement retournés. Les opérations distantes sont refusées dans les sessions ordinaires. Revue native liée au hash de la révision au moment du contrôle, confirmation par nonce aléatoire et SHA-256 de la revue et de cette autorité, consommés une seule fois. Au moment de la création, vérification de l’autorité de la copie ITL, révision, métadonnées et identités; transaction existante crée uniquement une nouvelle playlist, et sa sauvegarde conserve la version précédente. L’index est rafraîchi et le nouveau PID vérifié avant reçu. La réponse d’échec ou incertaine bloque le bail pour éviter les doublons. Aucune autre opération d’écriture n’est exposée. Le consentement automatique n’est pas ajouté à l’Aide IA habituelle ni au mode Responses.

## Validation exécutée

Suite Rust complète finale : 224 réussis, 0 échec, 6 ignorés. Test Rust du vrai socket local : UID et capacité, démarrage distinct, recherche interdite hors demande, confirmation fausse ou nonce/hash incorrects, handoff consommé une seule fois, expiration de la demande, reprise avec un nouveau périmètre et nettoyage à la révocation. Test Qt/CLI natif dans un namespace privé sans réseau, audio, périphériques ou collection réelle : deux créations distinctes (C–A–C puis B–A–B) via le même bail et des prompts séparés, une demande intermédiaire annulée; aucun changement avant confirmation, refus du rejeu après chaque confirmation et sur un nouveau prompt. Deux PID distincts, ordre exact dans l'ITL/réexport, hashes des trois WAV synthétiques, copie historique, marqueur et sauvegardes vérifiés. Redémarrage avec Aide IA générale activée mais bail absent; changement de bibliothèque, fermeture et révocation pendant revue nettoient le socket. Une modification externe de la fixture ITL après revue est refusée, sans réécriture de ses bytes ni marqueur ni sauvegarde supplémentaire. Le fichier synthétique a été restauré après fermeture. Aucun téléphone ni assistant Dot réel utilisé : le test emploie la CLI comme programme Linux même UID, ce qui valide le protocole et non l’identité d’un caller distant.

## Boîte de propositions (mode différé, candidat du 27 décembre)

Dans **Préférences → Aide IA → Commande distante depuis téléphone…**, choisissez **Activer la boîte de propositions (jusqu’à fermeture)** après le consentement local. Ce mode distinct ne permet aucune confirmation distante, même à un programme du même UID qui connaît la capacité. Le hook est disponible tant que Wapititune reste ouvert, jusqu’à révocation, changement de bibliothèque ou limite de 100 demandes par activation (et 20 000 opérations authentifiées); chaque recherche individuelle garde le délai de cinq minutes et 128 recherches maximum. Chaque demande ne permet qu’une seule proposition de 100 occurrences au plus.

Depuis le téléphone, transmettez au Dot les titres ou la demande de playlist comme d’habitude. La CLI locale utilise les mêmes opérations remote-list, remote-begin, search et propose. Attendre remote-status avec status **queued**, deferred=true et un reçu name/track_count/status=queued. Ce reçu signifie que la proposition est enregistrée dans la boîte, PAS qu’une playlist a été créée. Ne jamais appeler remote-confirm dans ce mode. Une autre demande peut ensuite commencer. En cas d’erreur, ne pas rejouer une proposition incertaine.

Les propositions sont conservées dans un fichier local privé (répertoire 0700, fichier 0600, verrou, écriture atomique) séparé du catalogue et lié à l’identité et au chemin de la bibliothèque. Elles restent disponibles après expiration de la recherche, révocation du hook et redémarrage. Aucun jeton de capacité ni prompt n’est conservé dans la boîte. Le hook lui-même ne se réactive jamais automatiquement au redémarrage. Jusqu’à 100 propositions en attente simultanément.

Sur l’ordinateur, utiliser **Distant actif (N)**, ou **Propositions (N)** lorsqu’un hook est inactif mais que la boîte contient des propositions. La boîte s’affiche dans la zone principale. Les réglages du hook restent dans Préférences → Aide IA. Sélectionner une liste, vérifier les titres ordonnés, cocher l’approbation puis cliquer Approuver. Le logiciel revalide l’autorité ITL, les identités persistantes et les métadonnées de chaque occurrence avant d’écrire une seule playlist par la transaction native existante. Une modification des métadonnées après le dépôt exige une nouvelle proposition; les modifications d’autres playlists ne rendent pas automatiquement les propositions restantes obsolètes. Si le résultat est incertain, l’entrée nécessite une vérification manuelle et ne peut pas être rejouée automatiquement. Retirer une proposition ne modifie jamais la bibliothèque. Les appareils et les fichiers audio restent intacts.

Le mode de confirmation immédiate depuis le téléphone (2 h / 20 demandes) reste disponible séparément.
