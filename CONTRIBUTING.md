# Contributing

Thanks for helping make Alt Tab Mac better. It is free and stays free; every report, translation and fix counts.

## Reporting a problem

1. Check the [open issues](https://github.com/kodmanyagha/alt-tab-mac/issues) first; your problem may already be known.
2. In the app, open **Settings → General → Logs** and click **Copy diagnostic info**.
3. Click **Report a problem on GitHub…**, pick "Bug report" and paste the info into its field.

The diagnostic info lists the app and macOS versions, the permissions, how fast the panel opens and your settings
file. It holds no window titles or other personal data.

For problems that are hard to catch, set the log level to **Detailed**, reproduce the problem and attach the log file.
Look through it before sharing: verbose logs can contain window titles.

## Suggesting a feature

Open a "Feature request" and describe what you want to do and what gets in your way today. The need matters more
than a finished design.

## Translating

The interface is available in English, German, Portuguese, Spanish and Turkish. To add a language or fix a
translation, see [Translations](README.md#translations).

## Changing the code

1. Read [AGENTS.md](AGENTS.md): it holds the code rules for this repository (no `unwrap` outside startup, short
   functions, tests in the same file, and so on).
2. Build and run as described in [Building](README.md#building).
3. Before opening a pull request, make sure these pass:

   ```sh
   cargo fmt --check
   cargo clippy --all-targets
   cargo test
   ```

4. Keep a pull request to one change, and say in its description what it changes and how you tested it.

By contributing, you agree that your contribution is licensed under the
[GNU GPL v3.0 or later](LICENSE), like the rest of the project.
