# The Linux gates of the develop train (lanes.py develop): the Rust version of CI, its
# packages, the wasm target and cargo-nextest. On the Linux computer:
#
#   docker build -t lanes-train - < train.Dockerfile
#   docker run -d --name lanes-train --restart unless-stopped --memory 20g --cpus 12 \
#       -v lanes-train:/work -v lanes-cargo:/usr/local/cargo/registry lanes-train
#   docker exec lanes-train git clone -q https://github.com/Wildness7471/OpenECraft.git /work/OpenECraft
#
# and here: git config --global openecraft.trainDocker lanes-train,
# openecraft.trainSshDir /work/OpenECraft.
FROM rust:1.97.0-bookworm
RUN apt-get update \
 && apt-get install -y --no-install-recommends libxkbcommon-dev libgtk-3-dev libwayland-dev \
      libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
 && rm -rf /var/lib/apt/lists/* \
 && rustup component add clippy \
 && rustup target add wasm32-unknown-unknown \
 && curl -LsSf https://get.nexte.st/latest/linux | tar zxf - -C /usr/local/cargo/bin
# Without debug info and incremental files the build folder needs about half the disk.
ENV CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
WORKDIR /work
CMD ["sleep", "infinity"]
