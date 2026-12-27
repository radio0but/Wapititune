# Pont assistant local — Wapititune

Ce pont permet à un assistant **déjà autorisé par l'utilisateur à exécuter des commandes sur son poste Linux** de proposer une liste. Il ne crée aucune connexion au compte OpenAI, n'accède pas aux conversations ChatGPT/Dot, n'installe pas un serveur MCP public. Le Dot dans ChatGPT peut appeler le CLI sur l'ordinateur connecté si l'utilisateur lui demande explicitement de travailler sur cette session. Le pont ne lui accorde pas un accès au PC lui-même.

## Parcours utilisateur et Dot

1. Dans Préférences → Aide IA, activer la fonction (désactivée au départ). Ouvrir **Aide IA**, saisir la demande, sélectionner de 1 à 100 morceaux ou cocher le mode catalogue.
2. Cliquer **Envoyer à l’assistant local (5 min)**. Wapititune indique l'attente et les détails techniques affichent le répertoire de session privé (pas le secret). Dire au Dot : « Utilise mon pont Wapititune local pour proposer une liste avec cette sélection. » Ne jamais copier la capacité dans un chat ni un journal. Si plusieurs sessions sont listées, indiquer celle affichée. Pour une collection historique non modifiable, seule la consultation est autorisée.
3. L'assistant peut utiliser les commandes suivantes sur **le même poste, compte Linux et XDG_RUNTIME_DIR**. Ces exemples sont depuis le dossier du code; l'installation n'est pas requise.

   ```sh
   python3 scripts/wapititune-assistant.py list
   python3 scripts/wapititune-assistant.py prompt <répertoire-affiché>
   python3 scripts/wapititune-assistant.py metadata <répertoire-affiché>
   python3 scripts/wapititune-assistant.py propose <répertoire-affiché> < proposition.json
   ```

   La commande metadata renvoie seulement ce que l'utilisateur a préparé. La proposition doit contenir exactement `{"session":"<valeur du JSON metadata>","name":"Nom choisi","tracks":["t2","t1","t2"]}`. Le script lit la proposition sur stdin; utiliser le JSON comme donnée, jamais comme commande. Le secret d'authentification est lu localement de manière privée, pas dans les arguments ni le JSON renvoyé. Si XDG_RUNTIME_DIR manque ou ne correspond pas à celui de l'application, la connexion est refusée; utiliser la session locale affichée, ne pas chercher ailleurs.
4. La réception du JSON ne fait **aucune écriture** dans la bibliothèque : Wapititune présente la revue, le nom et chaque occurrence dans l'ordre. Seul l'utilisateur à la GUI peut cocher la confirmation puis cliquer Créer la liste. Les IDs et les métadonnées sont revérifiés à la revue et avant l'application, et la transaction native vérifie la révision et l'autorité de l'ITL. Pas de suppression, tags, audio, fichiers, sync, exécution de commandes ou autre action via le pont.

## Périmètre de sécurité

- Le listener n'existe que si la personne a activé l'Aide IA, préparé sa sélection (ou opté explicitement pour le mode catalogue) et autorisé ce pont. Socket Unix local 0600 dans un sous-répertoire aléatoire du XDG_RUNTIME_DIR owner 0700; le parent doit être canonique, appartenir à l'UID et être 0700. Le serveur vérifie SO_PEERCRED/euid avant de lire, puis une capacité aléatoire distincte du jeton de corrélation. Le client vérifie les propriétaires, permissions, socket et UID du serveur; le secret est lu d'un fichier régulier 0600 non symlink.
- Les opérations possibles sont prompt/metadata/propose en mode sélection, prompt/search/propose en mode catalogue. Requêtes JSON strictes, limite 32 Kio, délai absolu de lecture/écriture 750 ms, maximum 20 000 demandes authentifiées et une seule proposition par session. Aucun argument chemin dans le protocole. Chaque réponse est bornée à 100 morceaux, et une liste à 100 occurrences; IDs inconnus, jeton faux, actions supplémentaires, rejeu d'une proposition refusés.
- Fermeture/annulation, Révoquer, nouvelle sélection, changement de bibliothèque et application mettent fin au pont et effacent la session; expiration au bout de 5 minutes. Le listener et les deux fichiers temporaires connus sont retirés; aucune suppression récursive. Le journal GUI indique l'état sans jeton ni données privées persistantes. Le presse-papiers n'est jamais rempli automatiquement. Aucun accès réseau; l'assistant peut transmettre lui-même des métadonnées au service IA qu'il utilise, uniquement dans le cadre expressément choisi.
- Limite fondamentale : **un autre UID** ne peut ni lire la capacité ni se connecter normalement, et la vérification pair ajoute un contrôle. Un programme du **même UID** qui dispose déjà d'un accès arbitraire aux fichiers de l'utilisateur peut lire une capacité 0600, tout comme il peut lire sa bibliothèque. Ce n'est pas un sandbox contre un programme compromis du même compte, ni une preuve cryptographique que le processus est exclusivement Dot. La capacité éphémère autorise un client local et seulement les opérations de cette session. Une autre connexion n'ayant pas la capacité est refusée. Ne pas utiliser dans une session Linux non fiable. Pas d'accès automatique depuis un service distant.
- Le navigateur peut être ouvert séparément; aucune authentification OpenAI n'est intégrée dans cette étape. Pour l'étape officielle SIWC distincte, voir SIGN_IN_CHATGPT_FR.md.

## Tests exécutés

- Compilation Qt native hors réseau; deux tests Rust réels de socket Unix : permissions, UID incorrect simulé, jeton absent/faux, requête hors périmètre, métadonnées strictes, rejeu, révocation, expiration (durée de test réduite), répertoire non privé refusé. Le contrôle pair est aussi exécuté lors de chaque vraie connexion locale.
- `qt-desktop/tests/local_assistant.py` dans une isolation sans réseau ni appareil : Qt réel et processus CLI indépendant, trois autorisations différentes. Processus sans le bon secret refusé, IDs et action interdits refusés, rejeu refusé. Premier dépôt sans écriture, révocation puis ancien accès refusé; deuxième dépôt sans écriture, changement de bibliothèque et ancien accès refusé; troisième dépôt sans écriture automatique, confirmation GUI, une seule playlist C–A–C persistée à la réimportation indépendante. Original des trois WAV de silence, autre catalogue, métadonnées et sauvegarde de l'ITL exacts. Toutes les sessions ont été retirées.
- Régressions Qt : Aide IA manuelle (y compris ITL historique), sélection et Genius avec fournisseur simulé, ordre A–B–A et copies historiques protégées. Aucun test avec le compte ChatGPT réel ou la collection de l'utilisateur; aucune vraie permission Dot distante configurée.

## Autorisation distincte : recherche dans toute la bibliothèque

Le mode sélection reste le défaut. Après activation des Préférences, dans **Aide IA**, cocher « Autoriser la recherche dans les métadonnées de toute la bibliothèque (5 min) » et cliquer « Envoyer à l’assistant local (5 min) » après avoir saisi la demande. Aucune sélection manuelle n'est nécessaire et aucune collection entière n'est transmise automatiquement. Le Dot peut alors trouver des morceaux avec des critères précis, sans que l'utilisateur sélectionne un par un les titres.

Depuis le dossier du code, après l'accord explicite de l'utilisateur :

```sh
python3 scripts/wapititune-assistant.py list
printf '%s\n' '{"field":"artist","match":"exact","value":"Artiste exemple","limit":100}' |
  python3 scripts/wapititune-assistant.py search <répertoire-session>
```

Champs permis : `artist`, `title`, `album`, `genre`. Modes `exact` ou `contains` (au moins deux caractères en mode contains, sauf valeur vide pour parcourir la collection; casse Unicode ignorée, pas de correction d'accents ni de mot-clef SQL interprété). La recherche est faite sur la seule catégorie musique du catalogue courant, lecture SQLite sans ouverture des médias. Le résultat contient l'identifiant de session et titre, artiste, album, genre, durée, année, évaluation, nombre d’écoutes et identifiant persistant lorsqu’ils existent, avec des alias opaques stables dans la session pour les pistes déjà trouvées. `next_cursor` indique éventuellement la suite: fournir ce jeton dans `cursor` en conservant exactement le critère précédent. Un curseur est lié à ce critère et utilisable une fois. 1–100 résultats par requête, un million d’identités distinctes au maximum, 20 000 requêtes authentifiées incluant les autres appels, 5 minutes; un critère vide en mode `contains` permet de parcourir toute la collection. Limite de lecture SQLite 1,2 s et limites de métadonnées; en cas d'erreur ou d'enregistrement hors limites, une recherche échoue proprement plutôt que d'exposer un résultat non vérifié. Les recherches répétées de critères différents peuvent être combinées en une proposition, seulement avec les alias effectivement connus et dans la limite de 100 occurrences.

Construire le même JSON `{"session":"<session de la réponse search>","name":"Ma nouvelle liste","tracks":["<alias première piste>","<alias deuxième piste>"]}` puis utiliser le CLI propose. Le JSON n'a pas besoin de contenir les métadonnées, ni de chemin ou identifiant ITL. L'alias ne donne aucun pouvoir hors de cette autorisation. Le nom et l'ordre restent revus et confirmés physiquement dans Wapititune; pas de modification des listes existantes. La lecture des listes de lecture existantes et de leur appartenance est une extension distincte non implémentée par ce mode.

Le catalogue est consulté par un worker local, l'interface ne charge pas la collection de façon anticipée. Changer de bibliothèque ou révoquer détruit l'autorisation; une opération en cours ne renvoie pas une réponse après révocation/expiration. La création demeure une transaction séparée, avec validation d'autorité de l'ITL et des métadonnées exactes. Une bibliothèque historique demeure lecture seule.

Exemple de parcours complet : `{"field":"title","match":"contains","value":"","limit":100}` renvoie la première page. Refaire la même requête avec `"cursor":"<next_cursor>"` jusqu’à `null`. Les identifiants `id` sont des alias temporaires utilisables dans `propose`; `persistent_id` est l’identifiant de bibliothèque quand il est disponible, et ne remplace pas l’alias dans la proposition. `duration_ms` est en millisecondes, `rating` suit l’échelle du catalogue (généralement 0–100), les valeurs absentes sont `null` sauf durée absente qui vaut 0. Les données peuvent changer pendant le parcours : aucun instantané global n’est garanti et une proposition est refusée si ses métadonnées ont changé. Le protocole utilise un objet JSON par ligne sur le socket Unix local `bridge.sock`, avec `operation`, `token` et `query` ou `proposal`; le CLI lit le jeton privé dans `capability` et le masque. Aucune opération de modification ou suppression de morceau n’est disponible.

## Demandes naturelles et préférences

Préférences → Aide IA active durablement la fonctionnalité, désactivée par défaut. Ce réglage ne démarre aucun pont, ne connecte aucun compte, n'autorise aucun service réseau et ne confère aucun accès permanent. Le désactiver révoque immédiatement la session locale. La fenêtre Aide IA contient maintenant une demande en langage naturel. Choisissez la sélection volontaire ou cochez l’accès catalogue et cliquez sur **Envoyer à l’assistant local (5 min)** ; le texte reste en mémoire dans la session autorisée et n’est pas envoyé automatiquement. L'application affiche l'attente d'un assistant local connecté, pas une réponse simulée ChatGPT. Ne saisissez pas de secrets.

Le client local autorisé récupère la demande via :

```sh
python3 scripts/wapititune-assistant.py list
python3 scripts/wapititune-assistant.py prompt SESSION
```

La réponse est un objet strict `{version,session,text,scope}`, le texte UTF-8 est limité à 8 Kio. Même UID + capacité, cinq minutes maximum, aucune lecture de la demande après révocation, expiration ou dépôt de la proposition. Aucun fichier de prompt ou historique durable. L’assistant utilise les commandes existantes `metadata` ou `search` selon le périmètre, puis `propose`. L’ordre et le nom de la liste restent à vérifier et confirmer dans Wapititune. Les détails techniques et le copier-coller JSON manuel restent disponibles derrière un choix explicite. Une future intégration de connexion à ChatGPT nécessitera un chantier distinct.

## Mode téléphone distant facultatif

Le parcours ci-dessus garde sa confirmation dans Qt par défaut. Un bail distant distinct, désactivé par défaut, permet à l’assistant local déjà connecté de présenter la revue et recevoir l’accord dans la conversation du téléphone, puis soumettre la confirmation unique. Il ne prouve pas l’identité Dot ni téléphone; il exige une activation locale distincte, ne dure que pour la session et la bibliothèque autorisées, et n’expose aucun port réseau. Voir [le mode distant et son protocole](REMOTE_ASSISTANT_FR.md).
