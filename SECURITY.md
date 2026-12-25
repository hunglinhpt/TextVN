# Báo lỗ hổng bảo mật

**Tiếng Việt** · [English](#english)

Trang này dành cho người phát hiện lỗ hổng bảo mật trong TextVN. Lỗi gõ thông thường xin báo ở
[trang báo lỗi](https://github.com/hunglinhpt/TextVN/issues).

## Cách báo

Xin **đừng ghi chi tiết lỗ hổng ở nơi công khai** trước khi có bản vá.

1. Liên hệ riêng với người phát triển qua thông tin trên [trang GitHub](https://github.com/hunglinhpt).
2. Nếu không liên hệ riêng được, [mở một báo lỗi](https://github.com/hunglinhpt/TextVN/issues/new) chỉ ghi "Cần báo
   lỗ hổng bảo mật", không kèm chi tiết. Chúng tôi sẽ hẹn cách trao đổi riêng.

Khi trao đổi riêng, xin cho biết phiên bản TextVN, hệ điều hành, các bước tái hiện và ảnh hưởng bạn thấy.

Chúng tôi trả lời trong vòng 7 ngày làm việc. Bản vá được phát hành trong vòng 30 ngày, tuỳ mức độ nghiêm trọng.

## Phiên bản được hỗ trợ

Bản vá bảo mật chỉ có ở **bản mới nhất** của dòng 0.2. Nếu bạn dùng bản cũ hơn, hãy
[cập nhật](docs/user-guide.md#cập-nhật-lên-bản-mới).

## TextVN bảo vệ bạn thế nào

- Không kết nối mạng, không ghi nội dung bạn gõ vào log.
- Không gõ tiếng Việt và không học từ trong ô mật khẩu.
- Chạy bằng quyền của tài khoản bạn, không đòi quyền quản trị để gõ.
- Tệp phát hành có chữ ký GPG và Sigstore để bạn [tự kiểm tra](docs/user-guide.md#14-kiểm-tra-tệp-tải-về).

Xem thêm [chính sách riêng tư](PRIVACY_POLICY.txt).

---

# English

This page is for people who have found a security vulnerability in TextVN. Please report ordinary typing bugs on the
[issues page](https://github.com/hunglinhpt/TextVN/issues).

## How to report

Please **do not post vulnerability details in public** before a fix is available.

1. Contact the developer privately using the information on the [GitHub profile](https://github.com/hunglinhpt).
2. If you cannot reach them privately, [open an issue](https://github.com/hunglinhpt/TextVN/issues/new) that only says "I need
   to report a security vulnerability", with no details. We will arrange a private way to talk.

In the private report, please include the TextVN version, your operating system, the steps to reproduce and the impact you see.

We reply within 7 working days. Fixes are released within 30 days, depending on severity.

## Supported versions

Security fixes are only made in the **latest release** of the 0.2 series. If you use an older one, please
[update](docs/user-guide.md#cập-nhật-lên-bản-mới).

## How TextVN protects you

- It does not connect to the network and does not write what you type to its logs.
- It does not type Vietnamese or learn words in password fields.
- It runs with your own account's rights and does not need administrator rights to type.
- Release files are signed with GPG and Sigstore so you can [check them yourself](docs/user-guide.md#14-kiểm-tra-tệp-tải-về).

See also the [privacy policy](PRIVACY_POLICY.txt).
