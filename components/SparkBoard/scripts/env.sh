# Source after choosing an SSD work directory outside the extracted source.
: "${SPARKBOARD_WORK_DIR:?Set SPARKBOARD_WORK_DIR to an absolute SSD work directory}"
case "$SPARKBOARD_WORK_DIR" in
  /*) ;;
  *) echo 'SPARKBOARD_WORK_DIR must be absolute' >&2; return 1 ;;
esac
mkdir -p "$SPARKBOARD_WORK_DIR/tmp" "$SPARKBOARD_WORK_DIR/target"
export TMPDIR="$SPARKBOARD_WORK_DIR/tmp"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$SPARKBOARD_WORK_DIR/target}"
export CARGO_HOME="${CARGO_HOME:-$SPARKBOARD_WORK_DIR/cargo-home}"
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
