# 🌙 July Ruby IDE

<img src="https://github.com/ulsidae/July-Ruby-IDE/blob/main/img/img.jpg" height="400"/>

> A lightweight educational Ruby IDE originally developed for students at a youth center.

**However, I felt there was still more I could do with this project. So, alongside making the source code publicly available, I decided to port it to Rust as well.**

🦀 [GitHub Pages](https://ulsidae.github.io/July-Ruby-IDE/) | 🍯 [Download (Windows)](https://github.com/ulsidae/July-Ruby-IDE/releases/tag/v2.0) | 🔗 [Demo Video](https://youtu.be/TkjT8uIRhOw)

**July Ruby IDE** was originally developed as a lightweight Ruby development environment using Python and Tkinter.

Rather than attempting to compete with full-scale IDEs, this project focuses on something simpler:

> **Write Ruby → run it → observe the process → interact with it.**

It began as an experimental learning project to explore how a small development environment could connect a code editor, a local interpreter, and an interactive terminal.

Beyond the software itself, I also wanted to demonstrate at the youth center that one programming language could be used to build tools for another. I deliberately chose to use CRuby directly rather than relying on external gems, keeping the implementation straightforward and making the basic execution flow easier to demonstrate.

For more details, see the sections on educational applications and design trade-offs.

🌐 [日本語版 (Japanese Version)](https://github.com/ulsidae/July-Ruby-IDE/blob/main/README.ja.md) | 🌐 [Version française (French Version)](https://github.com/ulsidae/July-Ruby-IDE/blob/main/README.fr.md)

---

## 📖 Contents

| 📚 Table of Contents |
| :--- |
| [✨ Features](#features) |
| [⚙️ Architecture](#architecture) |
| [🎯 Why Build Another Ruby IDE?](#why-build-another-ruby-ide) |
| [🎨 Design Philosophy & Trade-offs](#design-philosophy--trade-offs) |
| [🧠 Engineering Lessons & Educational Applications](#engineering-lessons--educational-applications) |
| [🛠️ Built With](#built-with) |
| [🚀 Building and Running](#building-and-running) |
| [🌙 Why "July"?](#july) |
| [🧪 Project Status](#project-status) |
| [🧠 Core Insight](#core-insight) |
| [🌙 Author](#author) |

---

<a id="features"></a>

## ✨ Features

> The current release is **Version 3.0**, a Rust-based WebAssembly port.

<details>
<summary><strong>V1.0 - Prototype</strong></summary>

<img src="https://github.com/ulsidae/July-Ruby-IDE/blob/main/img/11111.PNG" height="400"/>

- Ruby code execution through a local interpreter
- Lightweight code editor built with Tkinter
- Basic suggestions for Ruby keywords
- File saving and loading for `.rb` files
- Adjustable editor font size
- Execution through the system console

</details>

<details>
<summary><strong>V2.0</strong></summary>

### 📝 Code Editor

- Lightweight editor built with Tkinter
- Ruby syntax highlighting
- Undo support
- Adjustable editor font size
- Tab-based indentation

### 💡 Autocomplete

Basic autocomplete for commonly used Ruby syntax and methods.

Suggestions currently cover:

- Ruby keywords
- Object-oriented programming methods
- I/O methods
- Enumerable methods
- String methods
- Array methods
- Hash methods
- Numeric methods
- Type conversion methods
- Proc / Lambda methods
- Miscellaneous Ruby methods

Suggestions can be accepted using:

- `Tab`
- `Enter`
- Double-click

</details>

<details>
<summary><strong>V2.1</strong></summary>

The codebase was restructured with cross-platform compatibility in mind, particularly to make future Linux support easier.

Windows-specific dependencies were removed from the program code.

Although the prebuilt release remains Windows-oriented, the source code can now be built directly on Linux and other supported environments.

</details>

<details>
<summary><strong>V3.0</strong></summary>

After reconsidering the accessibility of the original Python distribution, I decided to explore a different approach.

Partly for convenience and partly out of curiosity, I ported the project to Rust and WebAssembly, making it accessible directly through GitHub Pages.

The goal was to make the IDE available without requiring users to download and install a separate desktop program.

The core functionality remains largely consistent with the Python version, although the underlying execution architecture has changed.

</details>

---

### ▶️ Interactive Ruby Execution

The IDE provides:

- ▶ Run
- ■ Stop control (limited; does not forcibly terminate the Ruby runtime)
- Output and error display
- Interactive input through the browser's `prompt()` dialog
- Display execution results and exit status

In Version 3.0, output is collected during execution and displayed after the Ruby runtime finishes. This differs from the background output streaming used in the original desktop implementation.

---

### 🪟 Detachable Terminal

Would you prefer to keep the terminal separate from the main editor?

Simply click:

**Detach Terminal**

The terminal is moved into a separate window while remaining connected to the IDE.

You can restore it at any time using:

**Attach Terminal**

---

### 📂 File Management

Basic Ruby source file support:

- Save `.rb` files
- Load `.rb` files
- Edit and execute source code directly

---

<a id="architecture"></a>

## ⚙️ Architecture

<details>
<summary><strong>Original Design and Execution Flow</strong></summary>

July Ruby IDE was deliberately designed to keep its execution pipeline straightforward.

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
│  Integrated Terminal │
└──────────────────────┘
```

The Ruby interpreter runs as a separate process.

Python communicates with that process through:

- `subprocess`
- `stdin`
- `stdout`
- `stderr`
- `threading`
- `queue`

Output is read outside the Tkinter main thread, allowing the interface to remain responsive while Ruby code is running.

</details>

### Version 3.0 - Rust and WebAssembly

The latest version uses a different execution architecture.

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

The Rust component handles IDE-related functionality, including autocomplete, syntax highlighting data, and UI state management.

The actual Ruby execution is handled separately by the CRuby WebAssembly runtime.

JavaScript connects these components and manages the browser interface.

---

<a id="why-build-another-ruby-ide"></a>

## 🎯 Why Build Another Ruby IDE?

There are already excellent Ruby development environments available.

So why build another one?

The objective was never to compete with established tools such as RubyMine or VS Code.

Instead, I wanted to understand the mechanics behind a development environment by building a smaller one from scratch.

> **Build just enough IDE to understand what an IDE actually does.**

The project provided an opportunity to investigate:

- How source code is passed to an interpreter
- How standard input and output are handled
- How a running program interacts with its user
- How an editor and terminal communicate
- How program state is managed
- How different programming languages can work together

---

<a id="design-philosophy--trade-offs"></a>

## 🎨 Design Philosophy & Trade-offs

July Ruby IDE deliberately avoids becoming a feature-heavy development environment.

The project favors:

- Simplicity over feature count
- Visibility over abstraction
- Local execution over remote services
- Experimentation over production workflows

It is closer to a **Ruby playground with an IDE-shaped interface** than a professional Ruby development environment.

One of the main compromises was the decision not to implement RubyGems integration or a full language server.

Instead, the IDE relies on a predefined collection of Ruby keywords and methods to provide basic autocomplete.

This naturally limits its capabilities, but it also keeps the implementation relatively straightforward.

### 📌 Trade-offs

July Ruby IDE is an experimental and educational project.

It is **not** intended to replace professional Ruby development environments.

Current limitations include:

- Basic syntax highlighting rather than a full Ruby parser
- Basic autocomplete rather than language-server-based completion
- No debugging interface
- No support for managing external Ruby gems
- No Ruby language server integration
- No full RubyGems ecosystem support
- No reliable mechanism to forcibly terminate an active Ruby execution in Version 3.0

For larger Ruby projects, a full-featured environment such as VS Code or RubyMine is recommended.

**However, these limitations also helped reduce development time and made it possible to complete the project with a relatively small codebase.**

---

<a id="engineering-lessons--educational-applications"></a>

## 🧠 Engineering Lessons & Educational Applications

<details>
<summary><strong>Engineering Lessons (Preserved from an Earlier Development Stage)</strong></summary>

*Some of the following notes describe the original Python implementation and do not necessarily reflect the architecture of Version 3.0. They have been retained as part of the project's development history.*

July Ruby IDE started as a relatively simple Ruby code runner.

However, making it behave like an interactive development environment introduced a different set of engineering problems.

### From Code Execution to Process Management

Initially, the basic execution model was straightforward:

```text
Source Code
    ↓
Temporary .rb File
    ↓
Ruby Interpreter
    ↓
Output
```

This was sufficient for executing Ruby code, but not for interactive programs.

Once features such as `gets`, real-time output, and process termination became requirements, the Ruby interpreter had to be treated as a **running process**, rather than simply as a command that returned a result.

The implementation therefore had to handle:

- Process creation and termination
- Standard input communication
- Real-time `stdout` and `stderr` handling
- Background output processing
- Communication between the worker thread and the Tkinter interface
- Process status and exit handling

This changed the project's central question from:

> **"Can I run this Ruby code?"**

to:

> **"Can I manage and interact with a running Ruby program?"**

### Concurrency Driven by a Real Problem

The Ruby process can continue producing output while the GUI needs to remain responsive.

Reading process output directly from the Tkinter main thread could block the interface. To address this, July Ruby IDE uses a background thread to read process output and a `queue.Queue` to pass that data back to the UI.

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

The important lesson was not simply learning how to use threads.

It was learning to introduce concurrency **because the program had a concrete responsiveness problem that needed to be solved**.

### Redefining "Working"

The project also changed how I define whether software is actually working.

A Ruby program producing the expected output is only one part of correctness.

For an interactive development environment, the program must also:

- Remain responsive while code is running
- Display output as it is produced
- Accept user input
- Handle errors
- Allow the process to be stopped
- Keep the terminal and process state synchronized

In other words:

> **A program running successfully is not the same as a program behaving correctly while it runs.**

### Learning Through Constraints

July Ruby IDE deliberately keeps its technology stack small instead of relying on a language server or other heavyweight tooling.

This introduced limitations, but it also made the underlying execution model easier to understand.

Instead of hiding process management behind abstractions, I had to explicitly deal with:

- OS-level processes
- Standard streams
- Thread boundaries
- UI responsiveness
- Temporary source files
- Process lifecycle

The project therefore became less about building a feature-complete IDE and more about understanding the systems underneath one.

</details>

The development process involved investigating various technical and environmental constraints.

Eventually, I wanted to put those lessons into practice in a more meaningful context.

That led me to consider how the project could be used at a youth center.

There were two main educational objectives:

| 📚 Objective | Description |
| :--- | :--- |
| **1. Programming languages are means, not ends.** | Demonstrate that one programming language can be used to build tools for another. For example, Python can be used to develop an environment for Ruby. See [main.py](https://github.com/ulsidae/July-Ruby-IDE/blob/main/main.py). |
| **2. Lowering the barrier to programming.** | Introduce fundamental Ruby concepts through short and intuitive examples, such as `3.times { puts "Hello" }`, helping students gain the confidence to explore other languages, including C. |

The intention was not simply to teach Ruby syntax.

It was to show that programming languages are tools, and that learning one language can open the door to understanding others.

I eventually put this idea into practice through my educational volunteering.

---

<a id="built-with"></a>

## 🛠️ Built With

**Naturally, Rust! (Version 3.0)**

The original implementation was, of course, written in Python and Tkinter. However, I thought it would be rather interesting to bring the project to the web, so Rust and WebAssembly were chosen for the task.

One might reasonably ask why Rust. Well, why not?

- **Python** – Original desktop implementation
- **Tkinter** – Desktop graphical interface
- **Rust** – Core IDE logic and state management
- **WebAssembly** – Browser compatibility
- **CRuby WebAssembly** – Ruby execution runtime
- **HTML / CSS / JavaScript** – Browser interface and integration

---

<a id="building-and-running"></a>

## 🚀 Building and Running

<img src="https://github.com/ulsidae/July-Ruby-IDE/blob/main/img/cargo%20test.jpg" height="400"/>

> The Rust unit tests have passed. See [src/lib.rs](https://github.com/ulsidae/July-Ruby-IDE/blob/main/src/lib.rs) for the implementation and test cases.

Getting started is now considerably simpler.

Just follow the link below:

🦀 [GitHub Pages](https://ulsidae.github.io/July-Ruby-IDE/)

For those who prefer an offline environment, there are also alternative options:

- Build the original Python implementation using [main.py](https://github.com/ulsidae/July-Ruby-IDE/blob/main/main.py).
- Download the prebuilt [Windows program](https://github.com/ulsidae/July-Ruby-IDE/releases/tag/v2.0).

---

<a id="july"></a>

## 🌙 Why "July"?

The project was originally started in June.

It was named **July Ruby IDE** because Ruby is the birthstone associated with July.

A small coincidence eventually became the project's name.

---

<a id="project-status"></a>

## 🧪 Project Status

**Educational / Experimental**

An earlier note from the project reads:

> The project is intentionally small and may not grow into a full-scale IDE.

That remains true.

The project has served its original educational purpose, and I consider that goal accomplished.

Its main areas of exploration were:

- Developer tooling
- Code execution
- Process management
- Interactive terminals
- Syntax highlighting
- Autocomplete
- Lightweight GUI development

More importantly, I believe the project helped introduce other students to new possibilities in programming and encouraged them to explore what they might create themselves.

And that, to me, was a worthwhile outcome.

---

<a id="core-insight"></a>

## 🧠 Core Insight

July Ruby IDE started with a simple question:

> **"What actually happens when I press Run?"**

The answer became a small software project.

The editor is only the surface.

Understanding the execution pipeline is the real purpose of this project.

More importantly, it taught me to treat limitations as engineering problems to investigate, rather than merely accept them as constraints.

> **An idea is only the beginning. Engineering begins when you try to make it work.**

---

<a id="author"></a>

## 🌙 Author

Built by **ulsidae**.

A small experiment in building developer tools from scratch.
