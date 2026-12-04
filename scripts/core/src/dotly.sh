#!/usr/bin/env bash

dotly::list_bash_files() {
  grep --exclude-dir=*template* "#!/usr/bin/env bash" "${SLOTH_PATH:-}"/{bin,dotfiles_template,scripts,shell,installer,restorer,.agentic-workflow} -R | awk -F':' '{print $1}' 2> /dev/null | grep -v "/scripts/self/"
  grep --exclude-dir=*template* "#!/usr/bin/env sloth" "${SLOTH_PATH:-}"/{bin,dotfiles_template,scripts,shell,installer,restorer,.agentic-workflow} -R | awk -F':' '{print $1}' 2> /dev/null | grep -v "/scripts/self/"
  grep --exclude-dir=*template* "#!/bin/bash" "${SLOTH_PATH:-}"/{bin,dotfiles_template,scripts,shell,installer,restorer,.agentic-workflow} -R | awk -F':' '{print $1}' 2> /dev/null | grep -v "/scripts/self/"
  find "${SLOTH_PATH:-}"/{bin,dotfiles_template,scripts,shell,.agentic-workflow} -type f -name "*.sh" -not \( -path "*/scripts/*/src/template*/" -and -path "*/scripts/self" \) -print0 2> /dev/null | xargs -0 -I _ echo _ | grep -v "/shell/zsh" || true
}

dotly::list_dotfiles_bash_files() {
  grep --exclude-dir=*template* "#!/usr/bin/env bash" "${DOTFILES_PATH}/"{bin,scripts,shell,restoration_scripts} -R | awk -F':' '{print $1}' 2> /dev/null
  grep --exclude-dir=*template* "#!/usr/bin/env sloth" "${DOTFILES_PATH}/"{bin,scripts,shell,restoration_scripts} -R | awk -F':' '{print $1}' 2> /dev/null
  grep --exclude-dir=*template* "#!/bin/bash" "${DOTFILES_PATH}/"{bin,scripts,shell,restoration_scripts} -R | awk -F':' '{print $1}' 2> /dev/null
  find "${DOTFILES_PATH}/"{bin,scripts,shell,restoration_scripts} -type f -name "*.sh" -not -path "*/scripts/*/src/*template*" -print0 2> /dev/null | xargs -0 -I _ echo _ | grep -v "/shell/zsh" || true
}
