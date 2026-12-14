#!/usr/bin/env bash
# Browse the files house-keeper flags: preview, open, and rename them without leaving fzf.
#
#   type     filter the list
#   enter    open the selected file
#   ctrl-r   rename: edit the name in the prompt, enter to confirm, esc to cancel
#   esc      quit

self=$(realpath "$0")

# When fzf calls this script back, the first argument says which key was pressed.
case "$1" in
  enter)  # $2 = selected path, $3 = what is typed in the prompt
    if [[ $FZF_PROMPT == 'rename> ' ]]; then
      if [[ -n $3 && $3 != */* ]]; then
        mv -n -- "$2" "$(dirname -- "$2")/$3"
      fi
      echo 'enable-search+change-prompt(browse> )+clear-query+reload(house-keeper)'
    else
      setsid xdg-open "$2" >/dev/null 2>&1 &
    fi
    exit ;;
  esc)
    if [[ $FZF_PROMPT == 'rename> ' ]]; then
      echo 'enable-search+change-prompt(browse> )+clear-query'
    else
      echo 'abort'
    fi
    exit ;;
esac

house-keeper | fzf \
  --prompt 'browse> ' \
  --preview 'pdftotext -l 2 {} - | head -60' \
  --bind 'ctrl-r:disable-search+change-prompt(rename> )+transform-query(basename -- {})' \
  --bind "enter:transform('$self' enter {} {q})" \
  --bind "esc:transform('$self' esc)"
