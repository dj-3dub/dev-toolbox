# AWS Emulator (https://github.com/aws/aws-emulator): a local endpoint for the
# AWS APIs, plus the AWS CLI already pointed at it. AWS publishes no prebuilt
# image, so this installs their package, pinned and signature-checked.
FROM public.ecr.aws/amazonlinux/amazonlinux:2023-minimal

SHELL ["/bin/bash", "-o", "pipefail", "-c"]

# Only the latest release gets security fixes, so bump this regularly:
# https://github.com/aws/aws-emulator/releases
ARG AWS_EMULATOR_VERSION=1.0.1401
# Published at https://docs.aws.amazon.com/emulator/latest/userguide/getting-started-linux.html
ARG AWS_EMULATOR_SIGNER=98BCF336A3BE53B734E967C52E5BF49BD940F624

RUN microdnf install -y awscli-2 jq less groff-base tar gzip \
    && microdnf clean all

RUN base="https://downloads.aws.com/aws-emulator/packages/aws-emulator/LTS" \
    && file="aws-emulator-${AWS_EMULATOR_VERSION}-1-$(uname -m).rpm" \
    && GNUPGHOME="$(mktemp -d)" && export GNUPGHOME \
    && curl -fsSL "https://downloads.aws.com/keys/gpg/current.asc" | gpg --batch --dearmor -o "${GNUPGHOME}/aws.gpg" \
    && curl -fsSL -o /tmp/emulator.rpm "${base}/${file}" \
    && curl -fsSL -o /tmp/emulator.rpm.sig "${base}/${file}.sig" \
    && gpg --batch --no-autostart --no-default-keyring \
        --keyring "${GNUPGHOME}/aws.gpg" --status-fd 1 \
        --verify /tmp/emulator.rpm.sig /tmp/emulator.rpm \
        | grep -E "^\[GNUPG:\] VALIDSIG .*${AWS_EMULATOR_SIGNER}$" \
    && rpm -i /tmp/emulator.rpm \
    && rm -rf /tmp/emulator.rpm /tmp/emulator.rpm.sig "${GNUPGHOME}" \
    && mkdir -p /home/emulator && chown 1000:1000 /home/emulator

# The emulator listens on all container addresses so Docker can forward the
# port; publish it on 127.0.0.1 only. Its telemetry is on by default upstream.
ENV HOME=/home/emulator \
    EMULATOR_BIND_ADDRESS=0.0.0.0 \
    EMULATOR_TELEMETRY=off

# Point the AWS CLI in this image at the emulator, never at real AWS.
ENV AWS_ENDPOINT_URL=https://127.0.0.1:9297 \
    AWS_SHARED_CREDENTIALS_FILE=/home/emulator/.aws/emulator/9297/emulator_credentials \
    AWS_CONFIG_FILE=/home/emulator/.aws/emulator/9297/config \
    AWS_CA_BUNDLE=/home/emulator/.aws/emulator/9297/ca.pem \
    AWS_EC2_METADATA_DISABLED=true \
    AWS_DISABLE_HOST_PREFIX_INJECTION=true \
    AWS_REGION=us-east-1 \
    AWS_DEFAULT_REGION=us-east-1

USER 1000
WORKDIR /workspace

HEALTHCHECK --interval=10s --timeout=3s --start-period=20s \
    CMD curl -fsS --cacert "$AWS_CA_BUNDLE" "$AWS_ENDPOINT_URL/__admin/health" || exit 1

ENTRYPOINT ["aws-emulator"]
