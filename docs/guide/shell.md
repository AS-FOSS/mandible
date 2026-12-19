# Shell Integration

## Completions

The Homebrew, apt, dnf and Nix packages install completions. After `cargo install` or a direct download, mandible
prints the script itself, for bash, zsh, fish, elvish and PowerShell. For zsh:

```console
mkdir -p ~/.zfunc && mandible --completions zsh > ~/.zfunc/_mandible
```

Then add this line to `~/.zshrc`, above `compinit`:

```sh
fpath=(~/.zfunc $fpath)
```

Keep the file under your home folder. zsh silently skips completion folders it considers insecure, such as those under
`/tmp`.

In zsh and fish the tool name completes too: `mandible gi` and `Tab` suggests `git`. In bash it does not.

## Put a Command on Your Prompt

Add the line for your shell to `~/.bashrc` or `~/.zshrc`:

```sh
eval "$(mandible --shell-init bash)"
eval "$(mandible --shell-init zsh)"
```

Bash needs version 4.0 or newer.

Type a tool name and press `Ctrl-X m`. Browse, then press `Enter`. The command you selected, such as
`git commit --amend`, replaces your command line, ready to edit. `q` leaves the line as it was.

## Your Own Binding

The integration is a few lines of shell around `mandible --print-selection <tool>`. With that option, `Enter` prints the
selected command and exits. The interface draws on stderr, so stdout carries only the command. Run
`mandible --shell-init bash` to read the lines, and change them to use another key.
