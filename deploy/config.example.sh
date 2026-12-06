# Copie ce fichier en deploy/config.sh et remplis-le (deploy/config.sh n'est pas commité).

SSH_HOST=root@mon-vps.fr                 # accès SSH root au VPS
DOMAIN=uptime.mondomaine.fr              # domaine créé dans Virtualmin
APP_USER=mondomaine                      # utilisateur Linux du serveur virtuel Virtualmin
APP_DIR=/home/mondomaine/uptime-monitor  # dossier de l'application sur le VPS
REVERB_APP_KEY=                          # même valeur que REVERB_APP_KEY dans le .env du VPS
