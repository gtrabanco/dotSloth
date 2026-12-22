# fixture provenance: copied verbatim from scripts/shell/bash (##? block only)
##? BASH helpers
##?
##?
##? Usage:
##?   bash [-h | --help]
##?   bash [-v | --version]
##?   bash test_performance
##?
##? Options:
##?   -h --help     Show this help
##?   -v --version  Show the program version
##?
##? Author:
##?   Gabriel Trabanco Llano <gtrabanco@users.noreply.github.com>
##?
if [[ "${1:-}" == "-h" || "${1:-}" == "--help" || "${1:-}" == "-v" || "${1:-}" == "--version" ]] || package::is_installed docopts; then
  docs::parse "$@"
fi

case "${1:-}" in
  "test_performance")
    PATH="${HOME}/.cargo/bin:${PATH}"
    script::depends_on hyperfine

    if platform::command_exists brew; then
      HOMBREW_PREFIX="${HOMBREW_PREFIX:-$(brew --prefix)}"
    fi

    if [[ -n "${HOMEBREW_PREFIX:-}" && -x "${HOMBREW_PREFIX}/bin/bash" ]]; then
      hyperfine '/bin/bash -i -c exit' "${HOMBREW_PREFIX}/bin/bash -i -c exit" --warmup 1
    else
      hyperfine '/bin/bash -i -c exit' --warmup 1
    fi

    output::empty_line
    output::write "ZSH INFO:"
    output::write "  💻 System BASH 📂 /bin/bash           - $(/bin/bash --version | head -n1 | awk '{print $4}')"

    if [[ -n "${HOMEBREW_PREFIX:-}" && -x "${HOMBREW_PREFIX}/bin/bash" ]]; then
      output::write "  🍺 BREW BASH   📂 ${HOMBREW_PREFIX}/bin/bash - $("${HOMBREW_PREFIX}/bin/bash" --version | head -n1 | awk '{print $4}')"
    fi

    output::empty_line
    output::write "✨ Currently using $(command -v bash) ✨"
    ;;
  *)
    exit 1
    ;;
esac
