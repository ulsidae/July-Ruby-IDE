# 🌙 July Ruby IDE

<img src="https://github.com/ulsidae/July-Ruby-IDE/blob/main/img/img.jpg" height="400"/>

> Un environnement de développement Ruby léger, initialement conçu à des fins pédagogiques pour les élèves d'un centre de jeunesse.

**Cependant, j'avais le sentiment que ce projet pouvait aller encore plus loin. J'ai donc décidé de le porter également en Rust, tout en rendant son code source accessible au public.**

🦀 [GitHub Pages](https://ulsidae.github.io/July-Ruby-IDE/) | 🍯 [Télécharger (Windows)](https://github.com/ulsidae/July-Ruby-IDE/releases/tag/v2.0) | 🔗 [Vidéo de démonstration](https://youtu.be/TkjT8uIRhOw)

**July Ruby IDE** a été développé à l'origine comme un environnement de développement Ruby léger, utilisant Python et Tkinter.

Plutôt que de chercher à rivaliser avec des IDE complets, ce projet se concentre sur quelque chose de plus simple :

> **Écrire du Ruby → l'exécuter → observer son fonctionnement → interagir avec lui.**

À l'origine, il s'agissait d'un projet expérimental visant à explorer comment un environnement de développement minimal pouvait relier un éditeur de code, un interpréteur local et un terminal interactif.

Au-delà du logiciel lui-même, je souhaitais également montrer aux élèves du centre de jeunesse qu'un langage de programmation pouvait servir à créer des outils destinés à un autre langage. J'ai délibérément choisi d'utiliser CRuby directement, plutôt que de dépendre de gems externes, afin de conserver une implémentation simple et de rendre les mécanismes fondamentaux de l'exécution plus faciles à expliquer.

Pour en savoir plus, consultez les sections consacrées aux applications pédagogiques et aux compromis de conception.

🌐 [日本語版 (Version japonaise)](https://github.com/ulsidae/July-Ruby-IDE/blob/main/README.ja.md) | 🌐 [English Version (Version anglaise)](https://github.com/ulsidae/July-Ruby-IDE/blob/main/README.md)

---

## 📖 Sommaire

| 📚 Table des matières |
| :--- |
| [✨ Fonctionnalités](#features) |
| [⚙️ Architecture](#architecture) |
| [🎯 Pourquoi créer un autre IDE Ruby ?](#why-build-another-ruby-ide) |
| [🎨 Philosophie de conception et compromis](#design-philosophy--trade-offs) |
| [🧠 Enseignements techniques et applications pédagogiques](#engineering-lessons--educational-applications) |
| [🛠️ Technologies utilisées](#built-with) |
| [🚀 Compilation et exécution](#building-and-running) |
| [🌙 Pourquoi « July » ?](#july) |
| [🧪 État du projet](#project-status) |
| [🧠 Idée fondamentale](#core-insight) |
| [🌙 Auteur](#author) |

---

<a id="features"></a>

## ✨ Fonctionnalités

> La version actuelle est la **version 3.0**, un portage reposant sur Rust et WebAssembly.

<details>
<summary><strong>V1.0 - Prototype</strong></summary>

<img src="https://github.com/ulsidae/July-Ruby-IDE/blob/main/img/11111.PNG" height="400"/>

- Exécution de code Ruby à l'aide d'un interpréteur local
- Éditeur de code léger développé avec Tkinter
- Suggestions élémentaires pour les mots-clés Ruby
- Enregistrement et chargement de fichiers `.rb`
- Taille de police de l'éditeur ajustable
- Exécution via la console du système

</details>

<details>
<summary><strong>V2.0</strong></summary>

### 📝 Éditeur de code

- Éditeur léger développé avec Tkinter
- Coloration syntaxique Ruby
- Fonctionnalité d'annulation
- Taille de police ajustable
- Indentation à l'aide de la touche Tab

### 💡 Autocomplétion

Autocomplétion élémentaire pour les éléments de syntaxe et les méthodes Ruby les plus courants.

Les suggestions couvrent actuellement :

- Mots-clés Ruby
- Méthodes liées à la programmation orientée objet
- Méthodes d'entrée et de sortie (I/O)
- Méthodes Enumerable
- Méthodes String
- Méthodes Array
- Méthodes Hash
- Méthodes Numeric
- Méthodes de conversion de types
- Méthodes Proc / Lambda
- Diverses autres méthodes Ruby

Les suggestions peuvent être acceptées à l'aide de :

- `Tab`
- `Entrée`
- Un double-clic

</details>

<details>
<summary><strong>V2.1</strong></summary>

Le code source a été restructuré afin d'améliorer la compatibilité multiplateforme et de faciliter notamment une éventuelle prise en charge de Linux.

Les dépendances propres à Windows ont été supprimées du code de l'application.

Bien que la version précompilée reste principalement destinée à Windows, le code source peut désormais être compilé directement sous Linux et dans d'autres environnements compatibles.

</details>

<details>
<summary><strong>V3.0</strong></summary>

Après avoir réévalué l'accessibilité de la distribution originale basée sur Python, j'ai décidé d'explorer une autre approche.

En partie par souci de commodité et en partie par curiosité, j'ai porté le projet en Rust et WebAssembly afin de le rendre accessible directement depuis GitHub Pages.

L'objectif était de permettre aux utilisateurs d'accéder à l'IDE sans avoir à télécharger ni à installer un logiciel de bureau supplémentaire.

Les principales fonctionnalités restent globalement similaires à celles de la version Python, même si l'architecture d'exécution sous-jacente a changé.

</details>

---

### ▶️ Exécution interactive de Ruby

L'IDE propose :

- ▶ Bouton Run (Exécuter)
- ■ Commande Stop (fonctionnalité limitée : elle ne permet pas d'interrompre de force l'environnement d'exécution Ruby)
- Affichage des sorties et des erreurs
- Saisie interactive via la boîte de dialogue `prompt()` du navigateur
- Affichage des résultats d'exécution et du code de sortie

Dans la version 3.0, les sorties sont collectées pendant l'exécution, puis affichées une fois l'environnement d'exécution Ruby terminé. Ce fonctionnement diffère de la transmission des sorties en arrière-plan utilisée dans l'implémentation de bureau originale.

---

### 🪟 Terminal détachable

Vous préférez conserver le terminal séparément de l'éditeur principal ?

Il suffit de cliquer sur :

**Detach Terminal**

Le terminal est déplacé dans une fenêtre distincte tout en restant connecté à l'IDE.

Vous pouvez le réintégrer à tout moment à l'aide de :

**Attach Terminal**

---

### 📂 Gestion des fichiers

Prise en charge élémentaire des fichiers source Ruby :

- Enregistrement de fichiers `.rb`
- Chargement de fichiers `.rb`
- Modification et exécution directe du code source

---

<a id="architecture"></a>

## ⚙️ Architecture

<details>
<summary><strong>Conception originale et flux d'exécution</strong></summary>

July Ruby IDE a volontairement été conçu autour d'un pipeline d'exécution aussi simple que possible.

```text
┌──────────────────────┐
│      Ruby Editor     │
│      Tkinter Text    │
└──────────┬───────────┘
           │
           │ Run
           ▼
┌──────────────────────┐
│   Temporary .rb File │
└──────────┬───────────┘
           │
           │ subprocess.Popen()
           ▼
┌──────────────────────┐
│   Local Ruby Runtime │
└──────────┬───────────┘
           │
       stdout / stderr
           │
           ▼
┌──────────────────────┐
│     Output Queue     │
│  threading + queue   │
└──────────┬───────────┘
           │
           ▼
┌──────────────────────┐
│     Integrated       │
│       Terminal       │
└──────────────────────┘
```

L'interpréteur Ruby s'exécute dans un processus distinct.

Python communique avec ce processus à l'aide de :

- `subprocess`
- `stdin`
- `stdout`
- `stderr`
- `threading`
- `queue`

Les sorties sont lues en dehors du thread principal de Tkinter, ce qui permet à l'interface de rester réactive pendant l'exécution du code Ruby.

</details>

### Version 3.0 - Rust et WebAssembly

La dernière version repose sur une architecture d'exécution différente.

```mermaid
flowchart TB
    USER["User"]

    subgraph FRONT["Frontend"]
        EDITOR["Editor"]
        EVENTS["Event Listeners"]
        RENDER["UI Renderer"]
        TERMINAL["Terminal"]
    end

    subgraph RUST_WASM["Rust WASM"]
        INIT["Initialize IDE"]
        AUTO["Autocomplete"]
        SYNTAX["Syntax Highlighting"]
        STATE["State Management"]
        SERIAL["serde-wasm-bindgen"]
    end

    subgraph RUBY_RUNTIME["Ruby Runtime"]
        LOAD["Load ruby.wasm"]
        RUN["Evaluate Ruby Code"]
        CAPTURE["Capture stdout / stderr"]
        BRIDGE["JavaScript prompt() Bridge"]
    end

    USER --> EDITOR
    EDITOR --> EVENTS

    EVENTS --> AUTO
    EVENTS --> SYNTAX
    EVENTS --> STATE

    INIT --> AUTO
    INIT --> SYNTAX
    AUTO --> SERIAL
    SYNTAX --> SERIAL
    SERIAL --> RENDER
    STATE --> RENDER

    EVENTS --> LOAD
    LOAD --> RUN
    RUN --> CAPTURE
    RUN <--> BRIDGE
    CAPTURE --> TERMINAL
    RENDER --> EDITOR
```

Le composant Rust prend en charge les fonctionnalités propres à l'IDE, notamment l'autocomplétion, les données de coloration syntaxique et la gestion de l'état de l'interface.

L'exécution du code Ruby proprement dite est assurée séparément par l'environnement d'exécution CRuby compilé en WebAssembly.

JavaScript relie ces différents composants et gère l'interface du navigateur.

---

<a id="why-build-another-ruby-ide"></a>

## 🎯 Pourquoi créer un autre IDE Ruby ?

Il existe déjà d'excellents environnements de développement pour Ruby.

Alors, pourquoi en créer un autre ?

L'objectif n'a jamais été de rivaliser avec des outils établis tels que RubyMine ou VS Code.

Je souhaitais plutôt comprendre les mécanismes internes d'un environnement de développement en en construisant un plus petit, à partir de zéro.

> **Construire juste assez d'IDE pour comprendre ce qu'un IDE fait réellement.**

Ce projet m'a donné l'occasion d'explorer :

- Comment le code source est transmis à un interpréteur
- Comment les flux d'entrée et de sortie standard sont gérés
- Comment un programme en cours d'exécution interagit avec son utilisateur
- Comment un éditeur et un terminal communiquent
- Comment l'état d'un programme est géré
- Comment différents langages de programmation peuvent fonctionner ensemble

---

<a id="design-philosophy--trade-offs"></a>

## 🎨 Philosophie de conception et compromis

July Ruby IDE évite volontairement de devenir un environnement de développement surchargé de fonctionnalités.

Le projet privilégie :

- La simplicité plutôt que la quantité de fonctionnalités
- La visibilité plutôt que l'abstraction
- L'exécution locale plutôt que les services distants
- L'expérimentation plutôt que les flux de travail propres aux environnements de production

Il s'apparente davantage à un **bac à sable Ruby doté d'une interface évoquant celle d'un IDE** qu'à un véritable environnement professionnel de développement Ruby.

L'un des principaux compromis a été de ne pas implémenter l'intégration de RubyGems ni un serveur de langage complet.

À la place, l'IDE s'appuie sur une collection prédéfinie de mots-clés et de méthodes Ruby pour proposer une autocomplétion élémentaire.

Cela limite naturellement ses capacités, mais permet également de conserver une implémentation relativement simple.

### 📌 Compromis et limitations

July Ruby IDE est un projet expérimental à vocation pédagogique.

Il **n'a pas vocation à remplacer les environnements professionnels de développement Ruby**.

Ses limitations actuelles comprennent :

- Une coloration syntaxique élémentaire, sans analyseur syntaxique Ruby complet
- Une autocomplétion élémentaire, sans suggestions basées sur un serveur de langage
- Aucune interface de débogage
- Aucune prise en charge de la gestion des gemmes Ruby externes
- Aucune intégration avec un serveur de langage Ruby
- Aucune prise en charge complète de l'écosystème RubyGems
- Aucun mécanisme fiable permettant d'interrompre de force une exécution Ruby en cours dans la version 3.0

Pour les projets Ruby de plus grande envergure, un environnement complet tel que VS Code ou RubyMine est recommandé.

**Cependant, ces limitations ont également permis de réduire le temps de développement et de mener le projet à bien avec une base de code relativement restreinte.**

---

<a id="engineering-lessons--educational-applications"></a>

## 🧠 Enseignements techniques et applications pédagogiques

<details>
<summary><strong>Enseignements techniques (conservés d'une phase antérieure du développement)</strong></summary>

*Certaines des notes suivantes décrivent l'implémentation Python originale et ne reflètent pas nécessairement l'architecture de la version 3.0. Elles ont été conservées afin de préserver l'historique du développement du projet.*

July Ruby IDE a commencé comme un simple exécuteur de code Ruby.

Cependant, lui donner le comportement d'un environnement de développement interactif a fait apparaître un ensemble de problèmes techniques d'une autre nature.

### De l'exécution du code à la gestion des processus

Au départ, le modèle d'exécution était relativement simple :

```text
Source Code
   ↓
Temporary .rb File
   ↓
Ruby Interpreter
   ↓
Output
```

Cela suffisait pour exécuter du code Ruby, mais pas pour faire fonctionner des programmes interactifs.

Dès lors que des fonctionnalités telles que `gets`, l'affichage des sorties en temps réel et l'interruption des processus sont devenues nécessaires, l'interpréteur Ruby a dû être considéré comme un **processus en cours d'exécution**, plutôt que comme une simple commande renvoyant un résultat.

L'implémentation a donc dû prendre en charge :

- La création et l'arrêt des processus
- La communication via l'entrée standard
- La gestion en temps réel de `stdout` et `stderr`
- Le traitement des sorties en arrière-plan
- La communication entre le thread de travail et l'interface Tkinter
- La gestion de l'état et de la fin des processus

La question centrale du projet est alors passée de :

> **« Est-ce que je peux exécuter ce code Ruby ? »**

à :

> **« Est-ce que je peux gérer un programme Ruby en cours d'exécution et interagir avec lui ? »**

### La concurrence, motivée par un problème concret

Le processus Ruby peut continuer à produire des sorties pendant que l'interface graphique doit rester réactive.

Lire directement les sorties du processus depuis le thread principal de Tkinter risquait de bloquer l'interface. Pour résoudre ce problème, July Ruby IDE utilise un thread en arrière-plan pour lire les sorties du processus, ainsi qu'une `queue.Queue` pour transmettre ces données à l'interface utilisateur.

```text
Ruby Process
   ↓
stdout / stderr
   ↓
Background Thread
   ↓
Output Queue
   ↓
Tkinter Main Thread
   ↓
Terminal
```

L'enseignement important n'était pas simplement d'apprendre à utiliser les threads.

Il s'agissait de comprendre qu'il fallait introduire de la concurrence **parce que le programme présentait un véritable problème de réactivité qu'il fallait résoudre**.

### Redéfinir la notion de « bon fonctionnement »

Ce projet a également changé ma manière de déterminer si un logiciel fonctionne réellement.

Le fait qu'un programme Ruby produise le résultat attendu ne représente qu'une partie de sa correction.

Dans un environnement de développement interactif, le programme doit également :

- Rester réactif pendant l'exécution du code
- Afficher les sorties au fur et à mesure de leur production
- Accepter les entrées de l'utilisateur
- Gérer les erreurs
- Permettre l'interruption du processus
- Maintenir la synchronisation entre le terminal et l'état du processus

En d'autres termes :

> **Un programme qui s'exécute correctement n'est pas nécessairement un programme qui se comporte correctement pendant son exécution.**

### Apprendre grâce aux contraintes

July Ruby IDE conserve volontairement une pile technologique réduite, plutôt que de s'appuyer sur un serveur de langage ou d'autres outils plus lourds.

Cela a introduit certaines limitations, mais a également facilité la compréhension du modèle d'exécution sous-jacent.

Au lieu de dissimuler la gestion des processus derrière des abstractions, j'ai dû traiter explicitement :

- Les processus au niveau du système d'exploitation
- Les flux standard
- Les frontières entre les threads
- La réactivité de l'interface utilisateur
- Les fichiers source temporaires
- Le cycle de vie des processus

Le projet est ainsi devenu moins une tentative de créer un IDE doté de toutes les fonctionnalités qu'un moyen de comprendre les mécanismes qui se trouvent derrière un tel environnement.

</details>

Le développement du projet m'a amené à étudier diverses contraintes techniques et environnementales.

J'ai finalement souhaité mettre ces enseignements en pratique dans un contexte plus concret.

Cela m'a conduit à réfléchir à la manière dont le projet pourrait être utilisé dans un centre de jeunesse.

Deux objectifs pédagogiques principaux ont alors été définis :

| 📚 Objectif | Description |
| :--- | :--- |
| **1. Les langages de programmation sont des moyens, pas des finalités.** | Montrer qu'un langage de programmation peut servir à créer des outils destinés à un autre langage. Par exemple, Python peut être utilisé pour développer un environnement destiné à Ruby. Voir [main.py](https://github.com/ulsidae/July-Ruby-IDE/blob/main/main.py). |
| **2. Rendre la programmation plus accessible.** | Introduire les concepts fondamentaux de Ruby à travers des exemples courts et intuitifs, tels que `3.times { puts "Hello" }`, afin d'aider les élèves à acquérir la confiance nécessaire pour explorer d'autres langages, notamment C. |

L'objectif n'était pas simplement d'enseigner la syntaxe de Ruby.

Il s'agissait de montrer que les langages de programmation sont des outils, et que l'apprentissage de l'un d'entre eux peut ouvrir la voie à la découverte des autres.

J'ai finalement mis cette idée en pratique dans le cadre de mes activités de bénévolat pédagogique.

---

<a id="built-with"></a>

## 🛠️ Technologies utilisées

**Naturellement, Rust ! (Version 3.0)**

L'implémentation originale était, bien entendu, écrite en Python avec Tkinter. Cependant, j'ai trouvé qu'il serait intéressant de porter le projet sur le Web. J'ai donc choisi Rust et WebAssembly pour cette tâche.

On pourrait raisonnablement se demander pourquoi Rust. Eh bien, pourquoi pas ?

- **Python** – Implémentation originale pour ordinateur de bureau
- **Tkinter** – Interface graphique de bureau
- **Rust** – Logique centrale de l'IDE et gestion de l'état
- **WebAssembly** – Compatibilité avec les navigateurs
- **CRuby WebAssembly** – Environnement d'exécution Ruby
- **HTML / CSS / JavaScript** – Interface du navigateur et intégration des composants

---

<a id="building-and-running"></a>

## 🚀 Compilation et exécution

<img src="https://github.com/ulsidae/July-Ruby-IDE/blob/main/img/cargo%20test.jpg" height="400"/>

> Les tests unitaires Rust ont réussi. Consultez [src/lib.rs](https://github.com/ulsidae/July-Ruby-IDE/blob/main/src/lib.rs) pour découvrir l'implémentation et les cas de test.

La prise en main est désormais considérablement plus simple.

Il suffit de suivre le lien ci-dessous :

🦀 [GitHub Pages](https://ulsidae.github.io/July-Ruby-IDE/)

Pour ceux qui préfèrent un environnement hors ligne, d'autres possibilités sont également disponibles :

- Exécuter l'implémentation Python originale à l'aide de [main.py](https://github.com/ulsidae/July-Ruby-IDE/blob/main/main.py).
- Télécharger le [programme Windows précompilé](https://github.com/ulsidae/July-Ruby-IDE/releases/tag/v2.0).

---

<a id="july"></a>

## 🌙 Pourquoi « July » ?

Le développement du projet a commencé en juin.

Il a été baptisé **July Ruby IDE**, car le rubis est la pierre de naissance traditionnellement associée au mois de juillet.

Une petite coïncidence est finalement devenue le nom du projet.

---

<a id="project-status"></a>

## 🧪 État du projet

**Pédagogique / Expérimental**

Une ancienne note du projet indique :

> Le projet est volontairement modeste et n'a pas nécessairement vocation à devenir un IDE complet.

Cela reste vrai.

Le projet a rempli son objectif pédagogique initial, et je considère désormais cet objectif comme atteint.

Ses principaux domaines d'exploration étaient :

- Les outils de développement
- L'exécution du code
- La gestion des processus
- Les terminaux interactifs
- La coloration syntaxique
- L'autocomplétion
- Le développement d'interfaces graphiques légères

Plus important encore, je pense que ce projet a contribué à faire découvrir de nouvelles possibilités en programmation à d'autres élèves et les a encouragés à explorer ce qu'ils pourraient créer eux-mêmes.

Et à mes yeux, c'était déjà un résultat qui en valait la peine.

---

<a id="core-insight"></a>

## 🧠 Idée fondamentale

July Ruby IDE est parti d'une question toute simple :

> **« Que se passe-t-il réellement lorsque j'appuie sur Run ? »**

La réponse a pris la forme d'un petit projet logiciel.

L'éditeur n'est que la partie visible.

Comprendre le pipeline d'exécution constitue le véritable objectif de ce projet.

Plus important encore, ce projet m'a appris à considérer les limitations comme des problèmes techniques à étudier, plutôt que comme de simples contraintes à accepter.

> **Une idée n'est que le point de départ. L'ingénierie commence lorsqu'on essaie de la faire fonctionner.**

---

<a id="author"></a>

## 🌙 Auteur

Développé par **ulsidae**.

Une petite expérience autour de la création d'outils de développement à partir de zéro.
