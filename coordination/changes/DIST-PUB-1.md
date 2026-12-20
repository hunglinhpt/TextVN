# DIST-PUB-1 — Tự động đẩy gói lên Launchpad PPA, OBS, Fedora COPR / Automatic publishing to Launchpad PPA, OBS, Fedora COPR

Agent: claude-thread-k3tozo · Ngày / Date: 2026-12-20 · Yêu cầu của chủ repo / Owner request.

## Đề xuất dòng CHANGELOG (cho agent giữ rm-lock bản kế) / Proposed CHANGELOG lines

### Mới
- Linux: TextVN có thể cài và tự cập nhật qua kho của distro — PPA cho Ubuntu 24.04 trở lên
  (`sudo add-apt-repository ppa:hunglinhpt/textvn && sudo apt install textvn`), Fedora COPR
  (`sudo dnf copr enable hunglinhpt/textvn && sudo dnf install textvn`) và Open Build Service cho
  openSUSE, Debian 13, Ubuntu 26.04. Kênh nào có bản sẽ ghi trong README khi kênh đó đã hoạt động. (DIST-PUB-1)

### New
- Linux: TextVN can be installed and kept up to date from distribution repositories — a PPA for
  Ubuntu 24.04 and later, Fedora COPR, and the Open Build Service for openSUSE, Debian 13 and
  Ubuntu 26.04. The README lists each channel once it is live. (DIST-PUB-1)

## Kỹ thuật / Technical
- `.github/workflows/distro-publish.yml`: chạy sau `release-candidate` xanh của tag (hoặc tay / dry-run ở PR).
- `tools/release/make-source-tarball.sh` (tarball vendored tái lập), `build-deb-source.sh`, `build-srpm.sh`,
  `ubuntu-series.sh`, `publish-obs.sh`; `packaging/rpm/textvn.spec`; `prepare-ppa.sh` dùng chung các script này (G22).
- Snap Store: đánh giá lại, vẫn loại (chính sách classic + IME phải nằm trên host) — `docs/release/linux-distribution.md` §2.
- README chỉ cập nhật hướng dẫn cài khi kênh đã có bản thật (sau khi chủ repo làm bước tài khoản §4c).
