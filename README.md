# summarizer

> generating INDEX.md summary files for directory trees

# summarizer

The core CLI provided, summarizes all files in directory into INDEX.md. Finds available providers. Walks the file tree, first doing breadth-first walk up the tree. Then go back down the tree and run re-summarizers.

## resummarizer

Re-runs summarizer, but also provides the tree of INDEX.md files into the context for each summarization request, to provide more information.

## outputs

Summarizer takes options for where to write the summary

```ts
const INDEX_MD = "index-md" as const
const FRONTMATTER = "frontmatter" as const
const OUTPUT = FRONTMATTER | INDEX_MD
const Ouput = OUTPUT[]
```

A directory's frontmatter is a brief description of the whole directory, with the contents being a summary of each element inside.

# provider

> A tool that summarizes files in a directory, such as a MarkdownProvider

Summarizers providers offer ways of summarizing files. Typically each summary is a single agent execution, a unique session for the agent.

## Basic Types

```ts
type Zalgo<T> = T | Promise<T>
interface Provider<T> {
  exec(filepath: string): Zalgo<T>
  predicate(filepath: string, options: Partial<ProviderRequirements>): Zalgo<boolean>
  requirements(): Zalgo<ProviderRequirementsOptions>
}

type TextProvider = Provider<string>

interface ProviderRequirements {
  dirent: [nodejs dirent]
}
// map declaring if Provider needs the requirement
type ProviderRequirementFlags = Record<keyof<ProviderRequirements>, boolean>
```

## OpencodeMarkdownSummary

> Use opencode to summarize a file

Creates a new opencode session for each summary. Fed a prompt to explore the file & summarize it.

Can we engineer a nice explicit `summary[project]-[...paths]-<[re-]>[version-number]` session id for this?

Has optional list of other summaries that are provided in the prompt. Flag for providing in the system prompt.

## OpencodeDirectorySummary

## SummaryDimensions

An common option summarizers are provided, that describe aspects we might want for a summary.

| option         | description                                      |
| -------------- | ------------------------------------------------ |
| `stack`        | overview of relevant tech systems involved       |
| `feature`      | different features and capabilities of the topic |
| `structure`    | file structure review                            |
| `surface`      | write-ups on different api surfaces available    |
| `example`      | examples of use                                  |
| `alts`         | options or alternatives to consider              |
| `improvements` | noted improvements                               |
| `q`            | discussion questions                             |
| `decision`     | decision points                                  |

## provider/util

- `regexPredicate` turns regex or regex array into predicate
