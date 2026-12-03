# Architecture diagrams

These diagrams describe the actual implementation as of engine 0.1.0. Components labeled "future" do not exist and are shown for orientation only.

---

## 1. System context

```mermaid
graph TB
    User["Developer or data engineer"]
    CLI["meaningproof CLI<br/>(meaningproof-cli 0.1.0)"]
    Contract["Semantic contract<br/>(JSON file)"]
    Source["Source document<br/>(JSON file)"]
    Target["Target document<br/>(JSON file)"]
    Report["Verification report<br/>(JSON, stdout)"]
    ExitCode["Exit code<br/>0/1/2/3"]

    User -- "writes" --> Contract
    User -- "provides" --> Source
    User -- "provides" --> Target
    User -- "runs" --> CLI
    CLI -- "reads" --> Contract
    CLI -- "reads" --> Source
    CLI -- "reads" --> Target
    CLI -- "prints" --> Report
    CLI -- "returns" --> ExitCode

    style CLI fill:#e8f4f8
```

**What is outside MeaningProof's boundary**: the truth or completeness of the source document, the correctness of the contract, the mapping that produced the target, any downstream action taken on the report, and any identity or trust assertion about the data origin.

---

## 2. Logical architecture

```mermaid
graph TD
    subgraph CLI["meaningproof-cli (adapter)"]
        A1["Argument parsing"]
        A2["File I/O + size limit"]
        A3["Exit code mapping"]
    end

    subgraph Core["meaningproof-core (pure function)"]
        B1["parse_strict (json.rs)<br/>size, depth, duplicate keys, integer-only numbers"]
        B2["Contract model (contract.rs)<br/>format, version, rule validation"]
        B3["Rule evaluation (evaluate/)"]
        B4["Outcome aggregation (outcome.rs)<br/>FAIL > ERROR > INDETERMINATE > PASS"]
        B5["Report + disclosure (report.rs)<br/>deterministic serialization"]
        B6["Exact decimal (decimal.rs)<br/>rust_decimal, 28-digit limit"]
    end

    A1 --> A2
    A2 --> Core
    B1 --> B2
    B2 --> B3
    B3 --> B4
    B4 --> B5
    B6 -.used by.-> B3

    Core --> A3
```

Dependency direction: `meaningproof-cli` depends on `meaningproof-core`. The core has no dependency on the CLI, the file system, the network or the clock.

---

## 3. Verification data flow

```mermaid
sequenceDiagram
    participant CLI
    participant parse as parse_strict
    participant contract as Contract model
    participant eval as Rule evaluation
    participant agg as Aggregation
    participant report as Report

    CLI->>parse: contract bytes (≤ 8 MiB)
    parse-->>CLI: ERROR if oversized/invalid/float/duplicate key
    CLI->>contract: parsed JSON value
    contract-->>CLI: ERROR if unknown format/version/invalid rules
    CLI->>parse: source bytes
    CLI->>parse: target bytes
    CLI->>eval: source value, target value, each rule
    eval-->>agg: RuleResult (PASS/FAIL/INDETERMINATE/ERROR per rule)
    agg-->>report: headline outcome
    report-->>CLI: JSON report (redacted by default)
    CLI->>CLI: apply disclosure policy
    CLI->>CLI: print report, return exit code
```

---

## 4. Rule evaluation layers

```mermaid
graph LR
    subgraph "evaluate/"
        P["presence.rs<br/>absent / null / value gate<br/>(shared by all kinds)"]
        I["identity.rs<br/>string/integer byte equality"]
        M["monetary.rs<br/>amount + currency,<br/>minor-unit conversion"]
        Q["quantity.rs<br/>factor * source = target,<br/>unit label check"]
        R["reserved<br/>currency_conversion, relationship<br/>→ always INDETERMINATE"]
    end

    P --> I
    P --> M
    P --> Q
```

---

## 5. Trust boundary and security topology

```mermaid
graph TD
    subgraph "Untrusted inputs (all three)"
        C["Contract JSON"]
        S["Source JSON"]
        T["Target JSON"]
    end

    subgraph "Trust boundary: parse_strict"
        L1["Size check (≤ max_input_bytes)"]
        L2["UTF-8 check"]
        L3["JSON parse: reject floats, duplicate keys"]
        L4["Depth limit (127 accepted, serde_json)"]
    end

    subgraph "Trusted internal values"
        V["serde_json::Value tree"]
    end

    subgraph "Report disclosure boundary"
        RR["Redacted report (default)<br/>No input-derived values"]
        RF["Full report (--include-values)<br/>Values included"]
    end

    C --> L1
    S --> L1
    T --> L1
    L1 --> L2 --> L3 --> L4 --> V
    V --> RR
    V --> RF
```

---

## 6. Current deployment topology (local-first only)

```mermaid
graph LR
    Dev["Developer's machine"]
    Bin["meaningproof binary<br/>(cargo build --release --locked)"]
    Files["JSON files on disk<br/>(contract, source, target)"]
    Out["stdout (report)<br/>stderr (errors)<br/>exit code"]

    Dev --> Bin
    Bin --> Files
    Bin --> Out
```

No network, no database, no cloud credential, no runtime service. The binary reads files and writes to stdout.

---

## 7. Future deployment options (not implemented; shown for planning only)

```mermaid
graph TD
    subgraph "A — Current (implemented)"
        A["Local CLI<br/>cargo build, run on files"]
    end

    subgraph "B — Self-hosted (future, not designed)"
        B1["HTTP adapter<br/>(posts contract, source, target)"]
        B2["meaningproof-core library<br/>(unchanged)"]
        B1 --> B2
    end

    subgraph "C — Proof layer (future, not designed)"
        C1["Signing adapter (port)"]
        C2["Anchoring adapter (port)"]
        C3["Portable proof bundle"]
        B2 --> C1
        B2 --> C2
        C1 & C2 --> C3
    end
```

Options B and C require ADRs before any work starts. The core remains unchanged in both.

---

## 8. Component dependency map

```mermaid
graph BT
    meaningproof-cli --> meaningproof-core
    meaningproof-core --> serde
    meaningproof-core --> serde_json
    meaningproof-core --> rust_decimal

    future-typescript-verifier -.-> protocol-spec["Protocol specification<br/>(future, not written)"]
    meaningproof-core -.implements.-> protocol-spec

    style future-typescript-verifier fill:#f5f5f5,stroke:#ccc
    style protocol-spec fill:#f5f5f5,stroke:#ccc
```

Dashed edges are future relationships. The TypeScript verifier and the protocol specification do not exist.
