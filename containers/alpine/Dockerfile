FROM alpine:3.22

RUN apk add --no-cache \
    bash zsh git curl wget ca-certificates openssh-client \
    bind-tools iproute2 iputils net-tools tcpdump nmap mtr \
    jq yq fzf ripgrep fd bat eza tree tmux htop btop \
    docker-cli docker-cli-compose podman skopeo

WORKDIR /workspace

CMD ["/bin/bash"]
