# Mettre le moniteur en ligne (VPS Debian 12 + Virtualmin)

L'application tourne à côté de tes sites PHP, sans les toucher. Nginx reçoit les visites du domaine et les transmet au programme, qui tourne en arrière-plan sur le VPS.

Sur le VPS, quatre services tournent :

| Service | Rôle |
| --- | --- |
| `uptime-monitor-web` | le site |
| `uptime-monitor-queue` | les vérifications des moniteurs et l'envoi des e-mails |
| `uptime-monitor-reverb` | les mises à jour en direct des pages |
| `uptime-monitor-schedule.timer` | l'horloge : chaque minute, elle lance les vérifications dues |

Les données sont dans un seul fichier, `storage/app/database.sqlite`, dans le dossier de l'application. Il n'y a ni MySQL ni Redis à installer.

---

## Ce qu'il te faut

- Un accès SSH **root** au VPS, avec ta clé SSH (sans mot de passe à taper).
- Un domaine ou sous-domaine pour le moniteur, par exemple `uptime.mondomaine.fr`.
- Un compte gratuit sur [resend.com](https://resend.com) pour l'envoi des e-mails.
- Sur ta machine : `podman` et `npm`, déjà installés.

---

## 1. Créer le domaine dans Virtualmin

1. Crée un serveur virtuel (ou un sous-serveur) pour `uptime.mondomaine.fr`. Coche le site web et le SSL. PHP et MySQL ne servent à rien ici.
2. Active le certificat Let's Encrypt pour ce domaine (menu *SSL Certificate → Let's Encrypt*).
3. Note le **nom d'utilisateur Linux** de ce serveur virtuel. L'application tournera sous cet utilisateur.

## 2. Préparer l'envoi des e-mails (Resend)

1. Crée un compte sur resend.com.
2. Dans *Domains*, ajoute ton domaine. Resend affiche quelques enregistrements DNS : ajoute-les dans Virtualmin (*DNS Settings → DNS Records*), puis clique sur *Verify* chez Resend.
3. Dans *API Keys*, crée une clé et garde-la pour l'étape 4.

## 3. Remplir le fichier de configuration local

Sur ta machine, dans le projet :

```bash
cp deploy/config.example.sh deploy/config.sh
```

Ouvre `deploy/config.sh` et remplis-le : l'adresse SSH du VPS, le domaine, l'utilisateur Linux de l'étape 1 et le dossier de l'application. Ce fichier reste sur ta machine : il n'est pas envoyé sur GitHub.

## 4. Préparer le `.env` du VPS

```bash
cp deploy/env.production.example /tmp/uptime.env
```

Remplis `/tmp/uptime.env` :

- `APP_URL`, `REVERB_HOST` et `MAIL_FROM_ADDRESS` avec ton domaine ;
- `APP_KEY` : lance `cargo run -- key:generate --show` et colle le résultat ;
- `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET` : une valeur au hasard pour chacune, obtenue avec `openssl rand -hex 16` ;
- `RESEND_API_KEY` : la clé de l'étape 2.

Recopie aussi la valeur de `REVERB_APP_KEY` dans `deploy/config.sh`.

## 5. Installer les services sur le VPS (une seule fois)

```bash
deploy/setup.sh
```

Le script crée le dossier de l'application et installe les quatre services. Ensuite, envoie le `.env` (remplace par tes valeurs) :

```bash
scp /tmp/uptime.env root@mon-vps.fr:/home/mondomaine/uptime-monitor/.env
ssh root@mon-vps.fr "chown mondomaine: /home/mondomaine/uptime-monitor/.env && chmod 600 /home/mondomaine/uptime-monitor/.env"
rm /tmp/uptime.env
```

## 6. Brancher nginx

Sur le VPS, ouvre `/etc/nginx/sites-available/uptime.mondomaine.fr.conf`. Dans le bloc `server { ... }` qui contient `listen 443 ssl`, colle le contenu de `deploy/nginx.conf`. S'il y a déjà un `location / { ... }` dans ce bloc, supprime-le.

Puis vérifie et recharge nginx :

```bash
nginx -t && systemctl reload nginx
```

`nginx -t` doit répondre *syntax is ok*. Sinon, il indique la ligne en cause.

## 7. Mettre en ligne

```bash
deploy/deploy.sh
```

La première fois, la compilation prend plusieurs minutes. Les fois suivantes, elle est plus rapide. Le script :

1. compile le programme pour Debian 12 et construit les pages ;
2. envoie le tout sur le VPS ;
3. met la base de données à jour ;
4. redémarre les services.

Ouvre `https://uptime.mondomaine.fr` et crée ton compte.

---

## Mettre à jour plus tard

Après chaque changement, relance :

```bash
deploy/deploy.sh
```

## En cas de problème

Sur le VPS :

```bash
systemctl status uptime-monitor-web          # le service tourne-t-il ?
journalctl -u uptime-monitor-web -n 50       # ses 50 dernières lignes de journal
journalctl -u uptime-monitor-queue -f        # suivre les vérifications en direct
```

Remplace `web` par `queue`, `reverb` ou `schedule` pour voir les autres services.

## Sauvegarde

Toutes les données sont dans `storage/app/database.sqlite`. Ajoute le dossier de l'application aux sauvegardes de Virtualmin, ou copie ce fichier de temps en temps.
