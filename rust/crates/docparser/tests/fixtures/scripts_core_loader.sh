# fixture provenance: copied verbatim from scripts/core/loader (##? block only)
##? Adds a .Sloth loader in your current dotfiles if it was not added. If you
##? want to edit .bashrc or .zshenv, with your desired valur for DOTFILES_PATH
##? and you do not have defined yet in .bashrc, .zshenv or .zshrc, you can
##? use this script calling it with the variable DOTFILES_PATH. Example:
##?
##?   DOTFILES_PATH="${HOME}/.dotfiles" dot core loader --modify
##?
##? IMPORTANT!
##?     If your .bashrc file is not in ${HOME}/.bashrc, you can use the
##?   DEFAULT_BASHRC_FILE variable to set the path to your bashrc file. For
##?   .zshenv use DEFAULT_ZSHENV_FILE and for .zshrc use DEFAULT_ZSHRC_FILE.
##?
##? Usage:
##?   loader (-h | --help)
##?   loader (-v | --version)
##?   loader bashrc [--modify]
##?   loader (zsh | zshrc) [--modify]
##?   loader shellenv
##?   loader --modify
##?
##? Arguments:
##?   bashrc        Show or modify .bashrc content for .Sloth loading
##?   zsh           Show or modify .zshrc and .zshenv content for .Sloth loading
##?   zshrc         Alias of zsh
##?   shellenv      Print loader for given shell or autodetect which is the
##?                 current shell and prints the loader ready to use with eval.
##?
##? Options:
##?   -h --help     Show this help
##?   -v --version  Show the program version
##?   --modify      Modify zshrc (and zshenv) or bashrc or both and append the
##?                 loader at the end if it is not. If files in \`\${HOME}\`
##?                 \`.zshenv\`, \`.zshrc\` and \`.bashrc\` does not exist they
##?                 will be created.
##?
##? Author:
##?   Gabriel Trabanco Llano <gtrabanco@users.noreply.github.com>
##?
if ! ${DOTLY_INSTALLER:-false} && package::is_installed "docopts" || [[ "${1:-}" == "-h" || "${1:-}" == "--help" || "${1:-}" == "-v" || "${1:-}" == "--version" ]]; then
  docs::parse "$@"
  action="${1:-}"
else
  bashrc=false
  zshrc=false
  modify=false
  #shellcheck disable=SC2034
  shellenv=false
  action="$1"
  while [[ $# -gt 0 ]]; do
    case "${1:-}" in
      bashrc)
        $zshrc && output::error "\`bashrc\` subcommand is not compatible with \`zshrc\` subcommand" && exit 1
        bashrc=true
        action="bashrc"
        shift
        ;;
      zsh | zshrc)
        $bashrc && output::error "\`zshrc\` subcommand is not compatible with \`bashrc\` subcommand" && exit 1
        zshrc=true
        action="zshrc"
        shift
        ;;
      shellenv)
        #shellcheck disable=SC2034
        shellenv=true
        action="shellenv"
        shift
        ;;
      --modify)
        modify=true
        shift
        ;;
      *)
        ! $zshrc &&
          ! $bashrc &&
          ! $modify &&
          output::error "\`--modify\` is mandatory option when no \`bashrc\` or \`zshrc\` subcommand are used" &&
          exit 1

        break 2
        ;;
    esac
  done
fi

case "${action:-${1:-}}" in
  # Any subcommand should be here
  bashrc)
    if ${modify:-false}; then
      if setup_bashrc 2>&1 | log::file "Setup .Sloth in .bashrc file"; then
        output::answer "🏁 Restart your \`bash\` shell to have .Sloth loaded"
      else
        output::error "🚨 Something went modifing your \`.bashrc\` file"
      fi
    else
      bashrc_load
    fi
    ;;
  zshrc)
    if ${modify:-false}; then
      if setup_zsh 2>&1 | log::file "Setup .Sloth in .zshenv & .zshrc files"; then
        output::answer "🏁 Restart your \`zsh\` shell to have .Sloth loaded"
      else
        output::error "🚨 Something went wrong modifing your .zshrc & .zshenv file"
      fi
    else
      zshrc_load
    fi
    ;;
  shellenv)
    [[ ! -f "${HOME}/.zimrc" ]] && zshrc_load zimrc | tee "${HOME}/.zimrc" > /dev/null 2>&1

    case "${SHELL##*/}" in
      bash)
        bashrc_load
        ;;
      *)
        zshrc_load zshenv
        output::empty_line
        zshrc_load zshrc
        ;;
    esac
    exit
    ;;
  *)
    if ${modify:-false}; then
      if setup_bashrc 2>&1 | log::file "Setup .Sloth in .bashrc file"; then
        output::answer "🏁 Restart your \`bash\` shell to have .Sloth loaded"
      else
        output::error "🚨 Something went wrong modifing your \`.bashrc\` file"
      fi

      if setup_zsh 2>&1 | log::file "Setup .Sloth in .zshenv & .zshrc files"; then
        output::answer "🏁 Restart your \`zsh\` shell to have .Sloth loaded"
      else
        output::error "🚨 Something went wrong modifing your .zshrc & .zshenv file"
      fi
    else
      output::error "Wrong parameters"
    fi
    ;;
esac
