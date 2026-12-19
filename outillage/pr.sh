#!/usr/bin/env bash
# Interactions GitHub PR pour le projet (nécessite gh authentifié).
# Opère sur la PR ouverte de la branche courante.
# Usage: outillage/pr.sh commentaires | resoudre | creer "Titre"
set -euo pipefail
cd "$(dirname "$0")/.."

action=${1:?action manquante: commentaires|resoudre|creer}
branche=$(git branch --show-current)
numero=$(gh pr list --head "$branche" --state open --json number --jq '.[0].number // empty')
if [ -z "$numero" ] && [ "$action" != "creer" ]; then
    echo "pas de PR ouverte pour la branche $branche"
    exit 1
fi

case "$action" in
    commentaires)
        gh api "repos/{owner}/{repo}/pulls/$numero/comments" \
            --jq '.[] | "\(.path):\(.line // "—") — \(.body)"'
        ;;
    resoudre)
        proprietaire=$(gh repo view --json nameWithOwner --jq '.nameWithOwner' | cut -d/ -f1)
        depot=$(gh repo view --json nameWithOwner --jq '.nameWithOwner' | cut -d/ -f2)
        ids=$(gh api graphql -f query="query { repository(owner: \"$proprietaire\", name: \"$depot\") { pullRequest(number: $numero) { reviewThreads(first: 50) { nodes { id isResolved } } } } }" \
            --jq '.data.repository.pullRequest.reviewThreads.nodes[] | select(.isResolved == false) | .id')
        for id in $ids; do
            gh api graphql -f query="mutation { resolveReviewThread(input: {threadId: \"$id\"}) { thread { id isResolved } } }" \
                --jq '.data.resolveReviewThread.thread.isResolved'
        done
        ;;
    creer)
        titre=${2:?titre manquant pour creer}
        git push -u origin "$branche"
        gh pr create --title "$titre" --body "$titre"
        ;;
    *)
        echo "action inconnue: $action" >&2
        exit 1
        ;;
esac
