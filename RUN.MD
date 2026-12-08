# Run the LeetCode CLI

## 1. Clone the project and run the CLI

```sh
git clone --branch leetcode-lookup https://github.com/Yule-Park/CS128-Honors-Project.git
cd CS128-Honors-Project
cargo run -- help
```

The `leetcode-lookup` branch contains the CLI and the sample solution, `two_sum.cpp`. You’ll need Git and a current stable [Rust toolchain](https://rustup.rs/) with Cargo. On Ubuntu or Debian, install the build dependencies with `sudo apt install build-essential pkg-config libssl-dev`.

The first run downloads and compiles the dependencies. When it finishes, you should see four commands listed: `identity`, `submit`, `status`, and `help`. You can run `help` without signing in.

## 2. Connect your LeetCode account

1. Sign in to your account at [LeetCode](https://leetcode.com/).
2. In Chrome, open **Inspect element → Application → Storage → Cookies** and select `https://leetcode.com`.
3. Find the cookies named `LEETCODE_SESSION` and `csrftoken`. You’ll use the **Value** column for each.
4. In the project directory, type `bash` and press Enter. Run the following lines **one at a time**. At each prompt, paste the matching cookie value and press Enter. The terminal hides your input.

```bash
read -rs 'LEETCODE_SESSION?Paste LEETCODE_SESSION: ' && echo
read -rs 'LEETCODE_CSRFTOKEN?Paste csrftoken: ' && echo
export LEETCODE_SESSION LEETCODE_CSRFTOKEN
cargo run -- identity
```

You should see `Signed in as <your username>`. Keep this terminal open for the remaining steps. If LeetCode does not recognize your session, sign in again and repeat this section with fresh cookie values. Keep these values private.

## 3. Submit the included Two Sum solution

```sh
cargo run -- submit 1 two_sum.cpp
```

Here, `1` is the LeetCode problem number for Two Sum, and `two_sum.cpp` is the included C++ solution. This command submits the file under your account, prints a submission ID, and waits for LeetCode to judge it. The expected result is `Verdict: Accepted`.

## 4. Check the verdict again

Replace `SUBMISSION_ID` with the number printed in the previous step.

```sh
cargo run -- status SUBMISSION_ID two-sum
```

The `two-sum` argument is the problem slug. It lets the CLI check saved submission history if live polling times out.
