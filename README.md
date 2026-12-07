# CS128-Honors-Project

## Group Name

CS 128 honors group 1

## Names

Andrew, Yule

## NETIDs

ak167, yulep2

## Project introduction

Our project is a command-line interface that lets users submit solutions to LeetCode and view the results from their terminal. We chose this project because we wanted to write, submit, and check our solutions without switching between our coding environment and the contest website.

## Technical overview

We use `clap` to parse commands, `reqwest` to communicate with LeetCode, `serde_json` to read responses, and `thiserror` to report file validation errors.

### Checkpoint 1

We implemented the basic commands and added support for reading local source files. The CLI identifies the programming language from the file extension. It supports C++ (`.cpp`), Python 3 (`.py`), Java (`.java`), and Rust (`.rs`).

### Checkpoint 2

We added authentication, submission, and verdict lookup. Given a public problem number, the CLI finds the problem's URL slug and internal question ID, submits the file, and prints the submission ID. It then checks the judge's result and displays the verdict.

## Running the CLI

Install Rust and Cargo. Open a terminal in the project folder containing `Cargo.toml`, then run:

```bash
cargo check
cargo run -- help
```

### 1. Sign in

Sign in to your own account at [LeetCode](https://leetcode.com/). In Chrome, open **Developer Tools → Application → Storage → Cookies** and select `https://leetcode.com`.

The CLI reads two environment variables from your terminal:

| Environment variable | LeetCode cookie |
| --- | --- |
| `LEETCODE_SESSION` | `LEETCODE_SESSION` |
| `LEETCODE_CSRFTOKEN` | `csrftoken` |

On macOS with zsh, run the following lines **one at a time**. At each prompt, paste the value of the corresponding cookie and press Return. The terminal hides your input. Keep both values private and out of Git.

```zsh
read -rs 'LEETCODE_SESSION?Paste the session cookie value: '; echo
read -rs 'LEETCODE_CSRFTOKEN?Paste the CSRF cookie value: '; echo
export LEETCODE_SESSION LEETCODE_CSRFTOKEN
cargo run -- identity
```

The `identity` command should print `Signed in as` followed by your LeetCode username. Run the remaining commands in that same terminal.

### 2. Submit a solution

From the project folder, submit the included C++ solution to **Two Sum**:

```bash
cargo run -- submit 1 two_sum.cpp
```

Here, `1` is the public LeetCode problem number and `two_sum.cpp` is the local source file. This command creates a real submission on your account. It prints the submission ID and waits for the verdict.

Example output from our project demo:

```text
Problem ID: 1
File: two_sum.cpp
Submission ID: 2211087206
Waiting for LeetCode to finish judging...
Verdict: Accepted
```

### 3. Check an existing submission

Use the ID printed by `submit` to check a result again. Replace `SUBMISSION_ID` with your own submission ID:

```bash
cargo run -- status SUBMISSION_ID two-sum
```

`two-sum` is the problem slug from the LeetCode URL. The slug is optional. Including it lets the CLI search your 20 most recent submissions for that problem if live polling times out. The `status` command does not create another submission.

## Challenges

One challenge was distinguishing LeetCode's public problem number from the internal question ID required for submission. Another was retrieving a verdict when live polling continued to report `PENDING` after judging had finished. We handled this by looking up the exact submission ID in the user's saved history for that problem.

## References

- [leetcode-cli](https://github.com/skygragon/leetcode-cli)
- [spotify-cli](https://github.com/kidskoding/spotify-cli)
- [project_cs128h](https://github.com/jshaughnessy24/project_cs128h)