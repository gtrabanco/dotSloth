# Needed dotly/sloth functions
#shellcheck disable=SC2148,SC1090,SC1091,2034
function cdd() {
  #shellcheck disable=SC2012
  cd "$(ls -d -- */ | fzf)" || echo "Invalid directory"
}

function _z() {
  fname=$(declare -f -F _z)
  Z_INSTALL_PATH="${Z_INSTALL_PATH:-${DOTFILES_PATH:-${HOME}/.dotfiles}/shell/zsh/.z}/z.sh"

  ! [[ -f "$Z_INSTALL_PATH" ]] && echo "Error: Could not find z.sh, use \`dot package add z\` first" && return 1

  unset -f z _z
  #shellcheck source=/dev/null
  [ -n "$fname" ] || . "$Z_INSTALL_PATH"

  _z "$1"
}

function z() {
  _z "$1"
}

function j() {
  _z "$1"
}

function recent_dirs() {
  # This script depends on pushd. It works better with autopush enabled in ZSH
  escaped_home=$(echo "$HOME" | sed 's/\//\\\//g')
  selected=$(dirs -p | sort -u | fzf)

  # shellcheck disable=SC2001
  cd "$(echo "$selected" | sed "s/\~/$escaped_home/")" || echo "Invalid directory"
}

function dot::undot() {
  [[ -z "${DOTLY_PATH:-}" ]] && return 1
  PATH="$(echo "$PATH" | sed -E "s|:${SLOTH_PATH:-}/bin||g")"
  printf 'export PATH="%s"' "${PATH//::/:}"
}

function dot::dotback() {
  printf 'export PATH="%s/bin:%s"' "${SLOTH_PATH:-}" "${PATH//::/:}"
}

##### Start of Homebrew Installation Patch #####
# export HOMEBREW_SLOTH=true
# export SLOTH_PATH="HOMEBREW_PREFIX/opt/dot"
##### End of Hombrew Installation Patch #####

# Advise no vars defines
if [ -z "${DOTFILES_PATH:-}" ] ||
  [ ! -d "${DOTFILES_PATH:-}" ] ||
  [ -z "${SLOTH_PATH:-}" ] ||
  [ ! -d "${SLOTH_PATH:-}" ]; then
  if [[ -d "$HOME/.dotfiles" && -d "${HOME}/.dotfiles/modules/dotly" ]]; then
    DOTFILES_PATH="${HOME}/.dotfiles"
    SLOTH_PATH="${DOTFILES_PATH}/modules/dotly"
    DOTLY_PATH="${SLOTH_PATH:-}"
  elif [[ -d "${HOME}/.dotfiles" && -d "${HOME}/.dotfiles/modules/sloth" ]]; then
    DOTFILES_PATH="${HOME}/.dotfiles"
    SLOTH_PATH="${DOTFILES_PATH}/modules/sloth"
    DOTLY_PATH="${SLOTH_PATH:-}"
  elif ! ${HOMBREW_SLOTH:-false}; then
    echo -e "\033[0;31m\033[1mDOTFILES_PATH or SLOTH_PATH is not defined or is wrong, .Sloth will fail\033[0m"
  fi
fi

# Envs
# GPG TTY
GPG_TTY="$(tty || echo -n)"
export GPG_TTY

# SLOTH_PATH & DOTLY_PATH compatibility
SLOTH_PATH="${SLOTH_PATH:-${DOTLY_PATH:-}}"
DOTLY_PATH="${DOTLY_PATH:-${SLOTH_PATH:-}}"

# Sloth aliases and functions
alias dotly='"${SLOTH_PATH:-}/bin/dot"'
alias lazy='"${SLOTH_PATH:-}/bin/dot"'
alias s='"${SLOTH_PATH:-}/bin/dot"'
alias undot='eval "$(dot::undot)"'
alias dotback='eval "$(dot::dotback)"'

if [[ -n "${DOTFILES_PATH:-}" && -d "${DOTFILES_PATH:-}" ]]; then
  #User variables & configuration
  [[ -r "${DOTFILES_PATH}/shell/exports.sh" ]] && . "${DOTFILES_PATH}/shell/exports.sh" || echo ".Sloth initializer: Error loading user exports"

  # Paths
  [[ -r "${DOTFILES_PATH}/shell/paths.sh" ]] && . "${DOTFILES_PATH}/shell/paths.sh" || echo ".Sloth initializer: Error loading user paths"
fi

# Temporary store user path in paths (this is done to avoid do a breaking change and keep compatibility with dotly)
[[ -n "${path[*]:-}" ]] && user_paths=("${path[@]:-}")
# Temporary PATH to the system paths
PATH="${PATH:+${PATH}:}$(command -p getconf PATH)"

#shellcheck disable=SC2034,SC2207
SLOTH_UNAME=($(command -p uname -sm))
if [[ -n "${SLOTH_UNAME[0]:-}" ]]; then
  SLOTH_OS="${SLOTH_UNAME[0]}"
  SLOTH_ARCH="${SLOTH_UNAME[1]}"
else
  SLOTH_OS="${SLOTH_UNAME[1]}"
  SLOTH_ARCH="${SLOTH_UNAME[2]}"
fi

# PR Note about this: $SHELL sometimes see zsh under certain circumstances in macOS
if [[ -n "${BASH_VERSION:-}" ]]; then
  SLOTH_SHELL="bash"
elif [[ -n "${ZSH_VERSION:-}" ]]; then
  SLOTH_SHELL="zsh"
else
  SLOTH_SHELL="${SHELL##*/}"
fi
export SLOTH_UNAME SLOTH_OS SLOTH_ARCH SLOTH_SHELL

###### Macports support ######
# Load macports paths in user paths because we prefer brew over macports
if [[ -x "/opt/local/bin/port" && -n "$BREW_PREFIX" ]]; then
  export user_paths=(
    "/opt/local/bin"
    "/opt/local/sbin"
    "${user_paths[@]}"
  )
  export MANPATH="/opt/local/share/man:$MANPATH"
elif [[ -x "/opt/local/bin/port" ]]; then
  export user_paths=(
    "/opt/local/bin"
    "/opt/local/sbin"
    "${user_paths[@]}"
  )
  export MANPATH="/opt/local/share/man:$MANPATH"
fi
###### End of Macports support ######

###### Interpreter resolution cache (issue #341) ######
# Deterministic interpreter spawns (`brew --prefix`, `gem env gempath`,
# `python3 site.USER_BASE`) are cached under `$XDG_CACHE_HOME/sloth` (falling
# back to `~/.cache/sloth`). A cache file holds two lines: the mtime of the
# binary that produced the value and the value itself, so an upgrade of the
# toolchain invalidates the entry. A warm cache spawns no interpreter; a cold
# or stale entry resolves live and rewrites the file. An unwritable cache dir
# disables caching instead of failing startup.
_sloth_cache_dir="${XDG_CACHE_HOME:-${HOME}/.cache}/sloth"
_sloth_cache_ready=false
if mkdir -p "$_sloth_cache_dir" 2> /dev/null; then
  chmod 700 "$_sloth_cache_dir" 2> /dev/null
  [[ -w "$_sloth_cache_dir" ]] && _sloth_cache_ready=true
fi

# sloth::mtime <path>
# Prints the modification time of <path>; `stat` differs between GNU and BSD.
sloth::mtime() {
  stat -c %Y "$1" 2> /dev/null || stat -f %m "$1" 2> /dev/null || echo unknown
}

# sloth::python_user_base
# Prints the python user base directory, trimmed of surrounding whitespace.
sloth::python_user_base() {
  command python3 -c 'import site; print(site.USER_BASE)' | command -p xargs
}

# sloth::cached <cache-name> <stamp> <resolver...>
# Prints the cached value while <stamp> still matches the producing binary,
# otherwise runs the resolver, stores the result and prints it.
sloth::cached() {
  local _name="$1" _stamp="$2" _file _stored_stamp _stored
  shift 2
  # An unknown stamp cannot be compared, so it must never be stored: a cached
  # `unknown` would match itself forever and freeze a stale value.
  if [[ $_sloth_cache_ready != true || $_stamp == unknown ]]; then
    "$@"
    return $?
  fi
  _file="${_sloth_cache_dir}/${_name}"
  if [[ -r "$_file" ]]; then
    {
      IFS= read -r _stored_stamp
      IFS= read -r _stored || true
    } < "$_file"
    if [[ $_stored_stamp == "$_stamp" ]]; then
      printf '%s\n' "$_stored"
      return 0
    fi
  fi
  _stored="$("$@")" || return $?
  if [[ -n "$_stored" ]]; then
    printf '%s\n%s\n' "$_stamp" "$_stored" > "$_file.tmp.$$" 2> /dev/null &&
      mv -f "$_file.tmp.$$" "$_file" 2> /dev/null || rm -f "$_file.tmp.$$" 2> /dev/null
  fi
  printf '%s\n' "$_stored"
}
###### End of interpreter resolution cache ######

###### Brew Package manager support ######

# BREW_BIN is necessary because maybe is not set the path where it is brew installed
if [[ -z "${BREW_BIN:-}" || ! -x "$BREW_BIN" ]]; then
  # Locating brew binary
  if [[ -x "${HOME}/.linuxbrew/bin/brew" ]]; then
    BREW_BIN="${HOME}/.linuxbrew/bin/brew"
    HOMEBREW_PREFIX="${HOME}/.linuxbrew"
  elif [[ -x "${HOME}/.homebrew/bin/brew" ]]; then
    BREW_BIN="${HOME}/.homebrew/bin/brew"
    HOMEBREW_PREFIX="${HOME}/.homebrew"
  elif [[ -x "${HOME}/homebrew/bin/brew" ]]; then
    BREW_BIN="${HOME}/homebrew/bin/brew"
    HOMEBREW_PREFIX="${HOME}/.homebrew"
  elif [[ -x "${HOME}/.brew/bin/brew" ]]; then
    BREW_BIN="${HOME}/.brew/bin/brew"
    HOMEBREW_PREFIX="${HOME}/.brew"
  elif [[ -x "/home/linuxbrew/.linuxbrew/bin/brew" ]]; then
    BREW_BIN="/home/linuxbrew/.linuxbrew/bin/brew"
    HOMEBREW_PREFIX="/home/linuxbrew/.linuxbrew"
  elif [[ -x "/opt/homebrew/bin/brew" ]]; then
    BREW_BIN="/opt/homebrew/bin/brew"
    HOMEBREW_PREFIX="/opt/homebrew"
  elif [[ -x "/usr/local/bin/brew" ]]; then
    BREW_BIN="/usr/local/bin/brew"
    HOMEBREW_PREFIX="/usr/local"
  elif command -v brew > /dev/null 2>&1; then
    BREW_BIN="$(command -v brew)"
  elif command -vp brew > /dev/null 2>&1; then
    BREW_BIN="$(command -vp brew)"
  fi
fi

if [[ -n "$BREW_BIN" ]]; then
  if [[ -z "${HOMEBREW_PREFIX:-}" ]]; then
    HOMEBREW_PREFIX="$(sloth::cached brew-prefix "$(sloth::mtime "$BREW_BIN")" "$BREW_BIN" --prefix)"
  fi
  HOMEBREW_PREFIX="${HOMEBREW_PREFIX:-}"
  HOMEBREW_CELLAR="${HOMEBREW_PREFIX}/Cellar"
  HOMEBREW_REPOSITORY="${HOMEBREW_PREFIX}/Homebrew"
  HOMEBREW_SHELLENV_PREFIX="$HOMEBREW_REPOSITORY"

  PATH="${HOMEBREW_PREFIX}/bin${PATH:+:${PATH}}"
  # Brew add gnutools in macos or bsd only and brew paths
  if [[ "$SLOTH_OS" == Darwin* ]]; then
    export path=(
      "${HOMEBREW_PREFIX}/opt/coreutils/libexec/gnubin"
      "${HOMEBREW_PREFIX}/opt/findutils/libexec/gnubin"
      "${HOMEBREW_PREFIX}/opt/gnu-sed/libexec/gnubin"
      "${HOMEBREW_PREFIX}/opt/gnu-tar/libexec/gnubin"
      "${HOMEBREW_PREFIX}/opt/gnu-which/libexec/gnubin"
      "${HOMEBREW_PREFIX}/opt/grep/libexec/gnubin"
      "${HOMEBREW_PREFIX}/opt/make/libexec/gnubin"
      "${user_paths[@]}"
      "${HOMEBREW_PREFIX}/bin"
      "${HOMEBREW_PREFIX}/sbin"
    )
  else
    # Brew paths
    export path=(
      "${user_paths[@]}"
      "${HOMEBREW_PREFIX}/bin"
      "${HOMEBREW_PREFIX}/sbin"
    )
  fi

  # Open SSL if exists
  [[ -d "${HOMEBREW_PREFIX}/opt/openssl@1.1/bin" ]] && path+=("${HOMEBREW_PREFIX}/opt/openssl@1.1/bin")

  #Homebrew ruby and python over the system
  [[ -d "${HOMEBREW_PREFIX}/opt/ruby/bin" ]] && path+=("${HOMEBREW_PREFIX}/opt/ruby/bin")
  [[ -d "${HOMEBREW_PREFIX}/opt/python/libexec/bin" ]] && path+=("${HOMEBREW_PREFIX}/opt/python/libexec/bin")

  # MANPATH & INFOPATH
  MANPATH="${HOMEBREW_PREFIX}/opt/coreutils/libexec/gnuman:${HOMEBREW_PREFIX}/share/man${MANPATH:+:$MANPATH}"
  INFOPATH="${HOMEBREW_PREFIX}/share/info:${INFOPATH:+:$INFOPATH}"

  export MANPATH INFOPATH HOMEBREW_PREFIX HOMEBREW_CELLAR HOMEBREW_REPOSITORY
  [[ -d "${HOMEBREW_PREFIX}/etc/gnutls/" ]] && export GUILE_TLS_CERTIFICATE_DIRECTORY="${GUILE_TLS_CERTIFICATE_DIRECTORY:-${HOMEBREW_PREFIX}/etc/gnutls/}"
else
  # No brew :(
  export path=(
    "${user_paths[@]}"
  )
fi
###### End of Brew Package manager support ######

###### PATHS ######
# Conditional paths
[ -d "${HOME}/.cargo/bin" ] && path+=("${HOME}/.cargo/bin")
[ -d "${JAVA_HOME:-}" ] && path+=("${JAVA_HOME}/bin")
if [[ -z "${GEM_HOME:-}" || ":${PATH}:" != *":${GEM_HOME}/bin:"* ]] && { command -v gem > /dev/null 2> /dev/null || command -vp gem > /dev/null 2>&1; }; then
  gem_bin="$(command -v gem || command -vp gem)"
  gem_paths="$(sloth::cached gem-gempath "$(sloth::mtime "$gem_bin")" "$gem_bin" env gempath 2> /dev/null)"
  path+=("${GEM_HOME}/bin")

  #shellcheck disable=SC2207
  [[ -n "$gem_paths" ]] && path+=($(echo "$gem_paths" | command -p tr ':' "\n" | command -p xargs -I _ echo _"/bin"))
fi

[ -d "${GOHOME:-}" ] && path+=("${GOHOME}/bin")
[ -d "${HOME}/.deno/bin" ] && path+=("${HOME}/.deno/bin")
if command -v python3 > /dev/null 2>&1; then
  python3_bin="$(command -v python3)"
  python_base="$(sloth::cached python-user-base "$(sloth::mtime "$python3_bin")" sloth::python_user_base)"
  python_path="${python_base%/}/bin"
  [[ -n "$python_base" && -d "$python_path" ]] && path+=("$python_path")
fi

if [ -d "${HOME}/.local/bin" ]; then
  path+=("${HOME}/.local/bin")
fi

path+=(
  "/usr/local/bin"
  "/usr/local/sbin"
)

# System paths
#shellcheck disable=SC2207
path+=($(command -p getconf PATH | command -p tr ':' '\n'))
{ [[ "${DOTLY_ENV:-PROD}" == "CI" ]] && echo ".Sloth initializer: End PATHs"; } || true
###### END OF PATHS ######
###### Load dotly core for your current BASH ######
if [[ -n "$SLOTH_SHELL" && -r "${SLOTH_PATH:-}/shell/${SLOTH_SHELL}/init.sh" ]]; then
  . "${SLOTH_PATH:-}/shell/${SLOTH_SHELL}/init.sh" || echo ".Sloth initializer: SHELL ($SLOTH_SHELL) initializer failed"
else
  printf "\033[0;31m\033[1mDOTLY Could not be loaded: Initializer not found for \`%s\`\033[0m\n" "${SLOTH_SHELL}"
fi
{ [[ "${DOTLY_ENV:-PROD}" == "CI" ]] && echo "End .Sloth initializer for \`$SLOTH_SHELL\`"; } || true
###### End of load dotly core for your current BASH ######

###### Load nix package manager if available ######
# Load single user nix installation in the shell
if [[ -r "${HOME}/.nix-profile/etc/profile.d/nix.sh" ]]; then
  #shellcheck disable=SC1091
  . "${HOME}/.nix-profile/etc/profile.d/nix.sh"

# Load nix env when installed for all os users
elif [[ -r "/etc/profile.d/nix.sh" ]]; then
  #shellcheck disable=SC1091
  . "/etc/profile.d/nix.sh"
fi
###### End of load nix package manager if available ######

###### .Sloth bin path first & Remove duplicated PATHs ######
PATH="${SLOTH_PATH:-}/bin:$PATH"

# Remove duplicated PATH's
#shellcheck disable=SC2016
PATH=$(printf %s "$PATH" | command -p awk -v RS=':' -v ORS='' '!a[$0]++ {if (NR>1) printf(":"); printf("%s", $0) }')
export PATH
###### End of .Sloth bin path first & Remove duplicated PATHs ######

###### User aliases & functions ######
if [[ -n "${DOTFILES_PATH:-}" && -d "$DOTFILES_PATH" ]]; then
  . "${DOTFILES_PATH}/shell/aliases.sh" || echo ".Sloth initializer: Error loading user aliases"
  . "${DOTFILES_PATH}/shell/functions.sh" || echo ".Sloth initializer: Error loading user functions"
fi
###### End of User aliases & functions ######

###### User init scripts ######
init_scripts_path="${DOTFILES_PATH:-}/shell/init.scripts-enabled"
if
  ${SLOTH_INIT_SCRIPTS:-true} &&
    [[ 
      -n "${DOTFILES_PATH:-}" &&
      -d "$init_scripts_path" ]]
then

  for init_script in "${DOTFILES_PATH}/shell/init.scripts-enabled"/*; do
    [[ -z "$init_script" || ! -e "$init_script" ]] && continue
    [[ -d "$init_script" ]] && continue

    # Resolve symlink target (macOS-compatible, no realpath needed)
    if [[ -L "$init_script" ]]; then
      _init_target="$(readlink "$init_script" 2> /dev/null)"
      [[ -n "$_init_target" ]] && init_script="$_init_target"
    fi

    [[ -z "$init_script" || ! -r "$init_script" ]] && continue

    { source "$init_script"; } || echo -e "\033[0;31m${init_script} could not be loaded\033[0m"
  done
fi
###### End of User init scripts ######

# Unset loader variables
unset init_script init_scripts_path BREW_BIN user_paths gem_bin gem_paths python_path python3_bin python_base
unset _sloth_cache_dir _sloth_cache_ready
unset -f sloth::cached sloth::mtime sloth::python_user_base
