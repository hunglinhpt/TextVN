// SPDX-License-Identifier: GPL-3.0-or-later
//!
//! Thiết kế nhẹ & sạch tuyệt đối (zero-dep, không I/O, không tải bộ dữ liệu MB):
//! - Mảng hằng `CATALOG` biên dịch tĩnh (~22 KB), phủ đủ 7 nhóm quen thuộc + nhóm 0 "Gần đây".
//! - Tìm kiếm song ngữ Việt–Anh **không phân biệt dấu** (`cuoi` / `cười` / `smile` đều khớp).
//! - Hỗ trợ mở rộng nhanh `:shortcode:` ngay trong ô gõ (`:smile:`, `:fire:`, `:ok:`, `:tim:`…)
//!   với rào chống kích hoạt nhầm trong URL / giờ (`12:30:00`) / C++/Rust (`std::fmt`).
//! - MRU giới hạn cứng 32 phần tử (`EmojiMru`) — G8: chỉ giữ mã glyph thuộc `CATALOG`, không lưu
//!   bất kỳ nội dung gõ hay chuỗi tự do nào của người dùng.

/// Số lượng tối đa emoji trong danh sách "Gần đây" (MRU).
pub const EMOJI_MRU_CAP: usize = 32;

/// Mã nhóm emoji (0 = Gần đây, 1..=7 = 7 nhóm quen thuộc).
pub const CAT_RECENT: u8 = 0;
pub const CAT_SMILEYS: u8 = 1;
pub const CAT_GESTURES: u8 = 2;
pub const CAT_SYMBOLS: u8 = 3;
pub const CAT_NATURE: u8 = 4;
pub const CAT_FOOD: u8 = 5;
pub const CAT_WORK: u8 = 6;
pub const CAT_ACTIVITIES: u8 = 7;

/// Một mục emoji trong danh mục tĩnh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmojiEntry {
    pub glyph: &'static str,
    pub shortcode: &'static str,
    pub category: u8,
    /// Từ khóa tiếng Việt (chữ thường, đã có cả bản không dấu trong từ khóa để tìm nhanh).
    pub vi: &'static str,
    /// Từ khóa tiếng Anh (chữ thường).
    pub en: &'static str,
    /// Chuỗi fold gộp (shortcode + en + vi, đã cắt ngắn) — trường tìm kiếm nhanh duy nhất (EMOJI-3 bench).
    pub hay: &'static str,
}

macro_rules! em {
    ($g:expr, $sc:expr, $cat:expr, $vi:expr, $en:expr) => {
        em!($g, $sc, $cat, $vi, $en, "")
    };
    ($g:expr, $sc:expr, $cat:expr, $vi:expr, $en:expr, $hay:expr) => {
        EmojiEntry {
            glyph: $g,
            shortcode: $sc,
            category: $cat,
            vi: $vi,
            en: $en,
            hay: $hay,
        }
    };
}
pub static CATALOG: &[EmojiEntry] = &[
    em!("💯", "100", 2, "100 điểm một trăm toàn bộ 100 diem mot tram", "100 a+ agree", "100 100 a+ agree 100 diem mot tram toan bo 100 die"),
    em!("🥇", "1st", 6, "huy chương huy chương vàng nhất vàng huy chuong huy chuong vang nhat", "1st first gold", "1st 1st first gold huy chuong huy chuong vang nhat"),
    em!("🥈", "2nd", 6, "bạc hai huy chương huy chương bạc bac hai huy chuong", "2nd medal place", "2nd 2nd medal place bac hai huy chuong huy chuong "),
    em!("🥉", "3rd", 6, "ba đồng huy chương huy chương đồng ba dong huy chuong", "3rd bronze medal", "3rd 3rd bronze medal ba dong huy chuong huy chuong"),
    em!("🎱", "8ball", 5, "8 bi-a 8 bóng bida quả bóng tám trò chơi 8 bi-a 8 bong bida", "8 8ball ball", "8ball 8 8ball ball 8 bi-a 8 bong bida qua bong tam"),
    em!("🆎", "ab", 7, "ab nhóm máu nhóm máu ab nút ab (nhóm máu) ab nhom mau nhom mau ab", "ab blood button", "ab ab blood button ab nhom mau nhom mau ab nut ab "),
    em!("🧮", "abacus", 6, "bàn tính tính toán ban tinh tinh toan", "abacus calculation calculator", "abacus abacus calculation calculator ban tinh tinh"),
    em!("🔤", "abc", 3, "abc bảng chữ cái chữ cái la tinh nhập nhập chữ cái la tinh abc bang chu cai chu cai", "abc alphabet input", "abc abc alphabet input abc bang chu cai chu cai la"),
    em!("🔠", "abcd", 3, "abcd chữ chữ hoa la tinh nhập nhập chữ hoa la tinh abcd chu chu hoa", "abcd input latin", "abcd abcd input latin abcd chu chu hoa la tinh nha"),
    em!("👊", "absolutely", 7, "cú đấm nắm đấm nắm tay siết chặt tay cu dam nam dam nam tay", "absolutely agree boom", "absolutely absolutely agree boom cu dam nam dam na"),
    em!("🧽", "absorbing", 6, "bọt biển hấp thụ hút làm sạch vệ sinh xốp bot bien hap thu hut", "absorbing cleaning porous", "absorbing absorbing cleaning porous bot bien hap t"),
    em!("🉑", "acceptable", 7, "“có thể chấp nhận” chữ tượng hình nút tiếng nhật “có thể chấp nhận” tiếng nhật “co the chap nhan” chu tuong hinh nut tieng nhat “co the chap nhan”", "acceptable button ideograph", "acceptable acceptable button ideograph “co the c"),
    em!("♿", "access", 1, "biểu tượng xe lăn lối vào người khuyết tật xe lăn bieu tuong xe lan loi vao nguoi khuyet tat", "access handicap symbol", "access access handicap symbol bieu tuong xe lan lo"),
    em!("🦻", "accessibility", 6, "hỗ trợ hỗ trợ tiếp cận nặng tai tai đeo thiết bị trợ thính ho tro ho tro tiep can nang tai", "accessibility aid ear", "accessibility accessibility aid ear ho tro ho tro "),
    em!("🫗", "accident", 7, "đổ chất lỏng đồ uống ly thủy tinh tràn trống rỗng do chat long do uong ly thuy tinh", "accident drink empty", "accident accident drink empty do chat long do uong"),
    em!("🪗", "accordion", 7, "accordion âm nhạc buổi hòa nhạc hộp bóp nhạc cụ phong cầm accordion am nhac buoi hoa nhac", "accordion box concertina", "accordion accordion box concertina accordion am nh"),
    em!("🧾", "accounting", 6, "biên nhận chứng từ ghi sổ sách giấy tờ chứng thực hóa đơn kế toán bien nhan chung tu ghi so sach", "accounting bookkeeping evidence", "accounting accounting bookkeeping evidence bien nh"),
    em!("🤹", "act", 6, "cân bằng đa năng đa nhiệm giữ thăng bằng kỹ năng người đàn ông tung hứng người tung hứng tung hứng can bang da nang da nhiem", "act balance balancing", "act act balance balancing can bang da nang da nhie"),
    em!("🎬", "action", 5, "bảng clapper diễn phim bang clapper dien phim", "action board clapper", "action action board clapper bang clapper dien phim"),
    em!("🤸", "active", 6, "hào hứng lăng nghiêng người nhào lộn nhào lộn thể dục thể dục dụng cụ vui vẻ hao hung lang nghieng nguoi nhao lon", "active cartwheel cartwheeling", "active active cartwheel cartwheeling hao hung lang"),
    em!("🎭", "actor", 5, "biểu diễn mặt nạ nghệ thuật nghệ thuật biểu diễn nhà hát bieu dien mat na nghe thuat", "actor actress art", "actor actor actress art bieu dien mat na nghe thua"),
    em!("📢", "address", 2, "địa chỉ công cộng loa phát thanh loa phóng thanh lớn dia chi cong cong loa phat thanh loa phong thanh", "address communication loud", "address address communication loud dia chi cong co"),
    em!("🩹", "adhesive", 7, "băng dán y tế băng dính băng vết thương bang dan y te bang dinh bang vet thuong", "adhesive bandage", "adhesive adhesive bandage bang dan y te bang dinh "),
    em!("🥹", "admiration", 6, "buồn chịu đựng giận giữ khóc mặt kìm nén nước mắt tự hào buon chiu dung gian giu", "admiration aww back", "admiration admiration aww back buon chiu dung gian"),
    em!("🎫", "admission", 5, "vào cửa vé vao cua ve", "admission stub ticket", "admission admission stub ticket vao cua ve vao cua"),
    em!("🎟", "admission_tickets", 5, "vào cửa vé vé vào cửa vao cua ve ve vao cua", "admission ticket tickets", "admission_tickets admission ticket tickets vao cua"),
    em!("🩷", "adorable", 7, "dễ thương hồng thích trái tim trái tim màu hồng yêu de thuong hong thich", "143 adorable cute", "adorable 143 adorable cute de thuong hong thich tr"),
    em!("💞", "adorbs", 2, "đang quay trái tim xoay vòng dang quay trai tim xoay vong", "143 adorbs anniversary", "adorbs 143 adorbs anniversary dang quay trai tim x"),
    em!("🥰", "adore", 6, "mặt cười với 3 trái tim phải lòng yêu yêu quý mat cuoi voi 3 trai tim phai long yeu", "3 adore crush", "adore 3 adore crush mat cuoi voi 3 trai tim phai l"),
    em!("👴", "adult", 2, "cụ ông đàn ông đầu hói già người lớn cu ong dan ong dau hoi", "adult bald elderly", "adult adult bald elderly cu ong dan ong dau hoi gi"),
    em!("🚡", "aerial", 7, "cáp cáp treo đường xe điện toa trần trên không cap cap treo duong xe dien", "aerial cable car", "aerial aerial cable car cap cap treo duong xe dien"),
    em!("🛬", "aeroplane", 7, "đến điểm đến hạ cánh máy bay máy bay đến nơi den diem den ha canh", "aeroplane airplane arrival", "aeroplane aeroplane airplane arrival den diem den "),
    em!("⚕", "aesculapius", 1, "biểu tượng y tế cán bộ rắn thần y học bieu tuong y te can bo ran than", "aesculapius medical medicine", "aesculapius aesculapius medical medicine bieu tuon"),
    em!("😨", "afraid", 1, "kinh hãi mặt mặt sợ hãi sợ sợ hãi kinh hai mat mat so hai", "afraid anxious blame", "afraid afraid anxious blame kinh hai mat mat so ha"),
    em!("🌍", "africa", 4, "châu âu châu phi địa cầu địa cầu thể hiện châu âu-châu phi thế giới trái đất chau au chau phi dia cau", "africa earth europe", "africa africa earth europe chau au chau phi dia ca"),
    em!("🪮", "afro", 7, "afro chải kiểu tóc afro lược pick tóc afro chai kieu toc afro", "afro comb groom", "afro afro comb groom afro chai kieu toc afro luoc "),
    em!("🔄", "again", 3, "làm mới mũi tên ngược chiều kim đồng nút mũi tên ngược chiều kim đồng hồ tua lại lam moi mui ten nguoc chieu kim dong", "again anticlockwise arrow", "again again anticlockwise arrow lam moi mui ten ng"),
    em!("🔞", "age", 3, "18 cấm cấm người dưới 18 tuổi giới hạn độ tuổi mười tám vị thành niên 18 cam cam nguoi duoi 18 tuoi", "18 age eighteen", "age 18 age eighteen 18 cam cam nguoi duoi 18 tuoi "),
    em!("🤝", "agreement", 6, "bắt tay đồng ý gặp mặt rung tay bat tay dong y gap mat", "agreement deal hand", "agreement agreement deal hand bat tay dong y gap m"),
    em!("🩼", "aid", 7, "đau gậy gậy chống hỗ trợ di chuyển khuyết tật nạng dau gay gay chong", "aid cane crutch", "aid aid cane crutch dau gay gay chong ho tro di ch"),
    em!("🪟", "air", 7, "cửa sổ không khí trong lành khung mở trong suốt xem cua so khong khi trong lanh khung", "air frame fresh", "air air frame fresh cua so khong khi trong lanh kh"),
    em!("✈", "airplane", 7, "bay di chuyển máy bay phi cơ tàu bay bay di chuyen may bay", "aeroplane airplane fly", "airplane aeroplane airplane fly bay di chuyen may "),
    em!("🛫", "airplane_departure", 7, "điểm khởi hành khởi hành làm thủ tục máy bay máy bay khởi hành tàu bay diem khoi hanh khoi hanh lam thu tuc", "aeroplane airplane check-in", "airplane_departure aeroplane airplane check-in die"),
    em!("🚨", "alarm", 7, "ánh sáng cảnh sát đèn hiệu đèn xe cảnh sát quay vòng xe hơi anh sang canh sat den hieu", "alarm alert beacon", "alarm alarm alert beacon anh sang canh sat den hie"),
    em!("⏰", "alarm_clock", 7, "báo thức đồng hồ đồng hồ báo thức muộn thời gian bao thuc dong ho dong ho bao thuc", "alarm clock hours", "alarm_clock alarm clock hours bao thuc dong ho don"),
    em!("🫎", "alces", 7, "động vật động vật có vú gạc nai sừng tấm nai sừng tấm bắc mỹ nai sừng xám dong vat dong vat co vu gac", "alces animal antlers", "alces alces animal antlers dong vat dong vat co vu"),
    em!("🍻", "alcohol", 5, "bia chạm cốc chạm cốc bia đồ uống nước giải khát quán ba bia cham coc cham coc bia", "alcohol bar beer", "alcohol alcohol bar beer bia cham coc cham coc bia"),
    em!("⚗", "alembic", 1, "bình chưng cất dụng cụ hóa học binh chung cat dung cu hoa hoc", "alembic chemistry tool", "alembic alembic chemistry tool binh chung cat dung"),
    em!("👾", "alien", 2, "đĩa bay khuôn mặt ngoài trái đất người ngoài hành tinh quái vật quái vật ngoài hành tinh sinh vật dia bay khuon mat ngoai trai dat", "alien creature extraterrestrial", "alien alien creature extraterrestrial dia bay khuo"),
    em!("👽", "alien2", 2, "đĩa bay giả tưởng khuôn mặt ngoài trái đất người ngoài hành tinh sinh vật dia bay gia tuong khuon mat", "alien creature extraterrestrial", "alien2 alien creature extraterrestrial dia bay gia"),
    em!("📡", "aliens", 2, "ăng-ten ăng-ten vệ tinh đĩa vệ tinh ang-ten ang-ten ve tinh dia", "aliens antenna contact", "aliens aliens antenna contact ang-ten ang-ten ve t"),
    em!("◕", "all", 7, "hình tròn góc phần tư phía trên bên trái rỗng hinh tron goc phan tu phia tren ben trai rong", "all but circle", "all all but circle hinh tron goc phan tu phia tren"),
    em!("🌰", "almond", 4, "hạt dẻ thực vật hat de thuc vat", "almond chestnut plant", "almond almond chestnut plant hat de thuc vat hat d"),
    em!("🦙", "alpaca", 6, "động vật lạc đà alpaca lạc đà guanaco lạc đà không bướu lạc đà vicuña len dong vat lac da alpaca lac da guanaco", "alpaca animal guanaco", "alpaca alpaca animal guanaco dong vat lac da alpac"),
    em!("🦁", "alpha", 6, "cung hoàng đạo cung sư tử mặt mặt sư tử sư tử cung hoang dao cung su tu mat", "alpha animal face", "alpha alpha animal face cung hoang dao cung su tu "),
    em!("〽", "alternation", 7, "ký hiệu ký hiệu thay đổi luân phiên thay đổi luân phiên ky hieu ky hieu thay doi luan phien thay doi luan phien", "alternation mark part", "alternation alternation mark part ky hieu ky hieu "),
    em!("😳", "amazed", 1, "choáng váng đỏ mặt mặt mặt đỏ ửng choang vang do mat mat", "amazed awkward crazy", "amazed amazed awkward crazy choang vang do mat mat"),
    em!("🫢", "amazement", 7, "hoài nghi kính nể kinh ngạc mặt với cặp mắt mở to và tay che miệng ngạc nhiên sợ hãi xấu hổ hoai nghi kinh ne kinh ngac", "amazement awe disbelief", "amazement amazement awe disbelief hoai nghi kinh n"),
    em!("🚶", "amble", 7, "dáng đi đang đi bộ đi bộ đi bộ leo núi đi lang thang đi thong dong người đi bộ tản bộ dang di dang di bo di bo", "amble gait hike", "amble amble gait hike dang di dang di bo di bo di "),
    em!("🚑", "ambulance", 7, "xe cấp cứu xe cộ xe cứu thương xe cap cuu xe co xe cuu thuong", "ambulance emergency vehicle", "ambulance ambulance emergency vehicle xe cap cuu x"),
    em!("🏈", "american", 5, "bóng bầu dục bóng bầu dục mỹ người mỹ quả bóng bong bau duc bong bau duc my nguoi my", "american ball bowl", "american american ball bowl bong bau duc bong bau "),
    em!("🌎", "americas", 4, "châu mỹ địa cầu thế giới thể hiện trái đất chau my dia cau the gioi", "americas earth globe", "americas americas earth globe chau my dia cau the "),
    em!("🦠", "amoeba", 6, "amip khoa học vi khuẩn vi rút vi trùng amip khoa hoc vi khuan", "amoeba bacteria microbe", "amoeba amoeba bacteria microbe amip khoa hoc vi kh"),
    em!("🤏", "amount", 6, "ít số lượng nhỏ tay chụm it so luong nho tay chum", "amount bit fingers", "amount amount bit fingers it so luong nho tay chum"),
    em!("🔣", "amp", 3, "〒♪&amp;% nhập nhập biểu tượng 〒♪&amp;% nhap nhap bieu tuong", "&amp; % ♪", "amp &amp; % ♪ 〒♪&amp;% nhap nhap bieu tuong "),
    em!("🏺", "amphora", 5, "bảo bình bình hoàng đạo nấu ăn uống vò hai quai bao binh binh hoang dao", "amphora aquarius cooking", "amphora amphora aquarius cooking bao binh binh hoa"),
    em!("🪬", "amulet", 7, "bùa hộ mệnh fatima hamsa mary miriam sự bảo vệ tay bua ho menh fatima hamsa", "amulet fatima fortune", "amulet amulet fatima fortune bua ho menh fatima ha"),
    em!("🎢", "amusement", 5, "con lăn công viên giải trí tàu lao dốc tàu lượn siêu tốc con lan cong vien giai tri tau lao doc", "amusement coaster park", "amusement amusement coaster park con lan cong vien"),
    em!("🫀", "anatomical", 7, "cơ quan cơ quan tim giải phẫu khoa tim mạch màu đỏ nhịp tim trái tim trái tim thật trung tâm co quan co quan tim giai phau", "anatomical beat cardiology", "anatomical anatomical beat cardiology co quan co q"),
    em!("🔱", "anchor", 3, "biểu tượng biểu tượng đinh ba công cụ đinh ba neo tàu bieu tuong bieu tuong dinh ba cong cu", "anchor emblem poseidon", "anchor anchor emblem poseidon bieu tuong bieu tuon"),
    em!("⚓", "anchor2", 1, "dụng cụ mỏ neo tàu dung cu mo neo tau", "anchor ship tool", "anchor2 anchor ship tool dung cu mo neo tau dung c"),
    em!("😇", "angel", 1, "giả tưởng hào quang mặt mặt cười có hào quang ngây thơ thiên thần gia tuong hao quang mat", "angel angelic angels", "angel angel angelic angels gia tuong hao quang mat"),
    em!("🪽", "angelic", 7, "bay bay lên cánh chim hàng không thần thoại thiên đường thiên thần bay bay len canh", "angelic ascend aviation", "angelic angelic ascend aviation bay bay len canh c"),
    em!("🗯", "anger", 3, "bong bóng bong bóng góc phải điên khí cầu tức giận bong bong bong bong goc phai dien", "anger angry balloon", "anger anger angry balloon bong bong bong bong goc "),
    em!("💢", "anger_symbol", 2, "biểu tượng giận giữ điên hài hước tức giận bieu tuong gian giu dien hai huoc", "anger angry comic", "anger_symbol anger angry comic bieu tuong gian giu"),
    em!("📏", "angle", 2, "cạnh thẳng thước kẻ thước thẳng toán canh thang thuoc ke thuoc thang", "angle edge math", "angle angle edge math canh thang thuoc ke thuoc th"),
    em!("😠", "angry", 1, "điên mặt mặt giận giữ tức giận dien mat mat gian giu", "anger angry blame", "angry anger angry blame dien mat mat gian giu tuc "),
    em!("👿", "angry_face_with_horns", 2, "ma quỷ mặt mặt giận dữ có sừng mặt giận giữ có sừng quỷ tiểu yêu tưởng tượng ma quy mat mat gian du co sung", "angry demon devil", "angry_face_with_horns angry demon devil ma quy mat"),
    em!("😧", "anguished", 1, "đau khổ mặt mặt đau khổ dau kho mat mat dau kho", "anguished face forgot", "anguished anguished face forgot dau kho mat mat da"),
    em!("🐏", "animal", 7, "cung bạch dương cung hoàng đạo cừu cừu đực cung bach duong cung hoang dao cuu", "animal aries horns", "animal animal aries horns cung bach duong cung hoa"),
    em!("🦶", "ankle", 6, "bàn chân đá dậm mạnh mắt cá chân ban chan da dam manh", "ankle feet foot", "ankle ankle feet foot ban chan da dam manh mat ca "),
    em!("💕", "anniversary", 2, "hai trái tim hẹn hò hôn yêu hai trai tim hen ho hon", "143 anniversary date", "anniversary 143 anniversary date hai trai tim hen "),
    em!("😖", "annoyed", 1, "mặt mặt xấu hổ xấu hổ mat mat xau ho xau ho", "annoyed confounded confused", "annoyed annoyed confounded confused mat mat xau ho"),
    em!("🟰", "answer", 7, "bằng dấu bằng đậm toán bang dau bang dam toan", "answer equal equality", "answer answer equal equality bang dau bang dam toa"),
    em!("🐜", "ant", 7, "côn trùng động vật kiến vườn con trung dong vat kien", "animal ant garden", "ant animal ant garden con trung dong vat kien vuon"),
    em!("📶", "antenna", 2, "ăng-ten di động điện thoại vạch ang-ten di dong dien thoai", "antenna bar bars", "antenna antenna bar bars ang-ten di dong dien thoa"),
    em!("🫪", "anxiety", 7, "căng phồng dễ tổn thương hoảng loạn lo lắng ngạc nhiên sốc cang phong de ton thuong hoang loan", "anxiety bloated panic", "anxiety anxiety bloated panic cang phong de ton th"),
    em!("🫦", "anxious", 7, "cắn môi hồi hộp khó chịu lo âu lo lắng sợ hãi tán tỉnh can moi hoi hop kho chiu", "anxious bite biting", "anxious anxious bite biting can moi hoi hop kho ch"),
    em!("😰", "anxious_face_with_sweat", 1, "lạnh mặt mặt lo lắng và toát mồ hôi mặt lo lắng và toát mồ hôi mồ hôi vội vã xanh da trời lanh mat mat lo lang va toat mo hoi", "anxious blue cold", "anxious_face_with_sweat anxious blue cold lanh mat"),
    em!("🧟", "apocalypse", 6, "halloween kinh dị tận thế xác chết sống lại xác sống zombie halloween kinh di tan the", "apocalypse dead halloween", "apocalypse apocalypse dead halloween halloween kin"),
    em!("🙇", "apology", 1, "cầu xin cử chỉ cúi người hối tiếc lấy làm tiếc lời xin lỗi người đang cúi đầu tha thứ tội nghiệp cau xin cu chi cui nguoi", "apology ask beg", "apology apology ask beg cau xin cu chi cui nguoi h"),
    em!("🍎", "apple", 5, "đỏ hoa quả táo do hoa qua tao", "apple diet food", "apple apple diet food do hoa qua tao do hoa qua ta"),
    em!("🈸", "application", 7, "“đơn xin” chữ tượng hình nút tiếng nhật “đơn xin” tiếng nhật “don xin” chu tuong hinh nut tieng nhat “don xin”", "application button ideograph", "application application button ideograph “don xi"),
    em!("👮", "apprehend", 2, "bắt giữ bị tóm cảnh sát cảnh sát nằm vùng công an dừng xe luật sĩ quan bat giu bi tom canh sat", "apprehend arrest citation", "apprehend apprehend arrest citation bat giu bi tom"),
    em!("♒", "aquarius", 1, "bảo bình cung hoàng đạo lá số tử vi người mang nước bao binh cung hoang dao la so tu vi", "aquarius bearer horoscope", "aquarius aquarius bearer horoscope bao binh cung h"),
    em!("◟", "arc", 7, "cung tròn góc phần tư phía dưới bên trái cung tron goc phan tu phia duoi ben trai", "arc circular left", "arc arc circular left cung tron goc phan tu phia d"),
    em!("🏹", "archer", 5, "cung cung hoàng đạo cung tên cung thủ mũi tên nhân mã cung cung hoang dao cung ten", "archer archery arrow", "archer archer archery arrow cung cung hoang dao cu"),
    em!("🫓", "arepa", 7, "arepa bánh mì bánh mì dẹt bánh mỳ cắt bánh mỳ cắt lát lavash pita thực phẩm arepa banh mi banh mi det", "arepa bread flatbread", "arepa arepa bread flatbread arepa banh mi banh mi "),
    em!("🫯", "argument", 7, "bất đồng quan điểm cãi nhau cãi vã đánh nhau náo loạn tranh luận vật lộn bat dong quan diem cai nhau cai va", "argument brawl debate", "argument argument brawl debate bat dong quan diem "),
    em!("♈", "aries", 1, "bạch dương chòm sao chòm sao bạch dương cung hoàng đạo cừu đực lá số tử vi bach duong chom sao chom sao bach duong", "aries horoscope ram", "aries aries horoscope ram bach duong chom sao chom"),
    em!("💪", "arm", 2, "bắp tay bắp tay gập lại cơ bắp gập lại hài hước bap tay bap tay gap lai co bap", "arm beast bench", "arm arm beast bench bap tay bap tay gap lai co bap"),
    em!("🪖", "army", 7, "chiến binh mũ bảo hiểm mũ sắt quân đội người lính quân đội quân sự chien binh mu bao hiem mu sat quan doi", "army helmet military", "army army helmet military chien binh mu bao hiem m"),
    em!("🛄", "arrived", 7, "hành lý nhận nơi nhận hành lý hanh ly nhan noi nhan hanh ly", "arrived baggage bags", "arrived arrived baggage bags hanh ly nhan noi nhan"),
    em!("🔙", "arrow", 3, "back mũi tên mũi tên back back mui ten mui ten back", "arrow back", "arrow arrow back back mui ten mui ten back back mu"),
    em!("🎨", "art", 5, "bảng màu bảo tàng nghệ thuật vẽ bang mau bao tang nghe thuat", "art artist artsy", "art art artist artsy bang mau bao tang nghe thuat "),
    em!("🚛", "articulated", 7, "di chuyển lái xe nối ô tô xe bán tải xe cộ xe tải di chuyen lai xe noi", "articulated car drive", "articulated articulated car drive di chuyen lai xe"),
    em!("🥋", "arts", 6, "đồng phục đồng phục võ thuật judo karate taekwondo thể thao võ thuật dong phuc dong phuc vo thuat judo", "arts judo karate", "arts arts judo karate dong phuc dong phuc vo thuat"),
    em!("⚱", "ashes", 1, "bình đựng di cốt bình đựng tro cốt cái chết tang lễ binh dung di cot binh dung tro cot cai chet", "ashes death funeral", "ashes ashes death funeral binh dung di cot binh du"),
    em!("🌏", "asia", 4, "châu á châu á-châu úc châu úc địa cầu thế giới thể hiện trái đất chau a chau a-chau uc chau uc", "asia asia-australia australia", "asia asia asia-australia australia chau a chau a-c"),
    em!("🥷", "assassin", 6, "ẩn chiến tranh đấu sĩ kẻ sát nhân kỹ năng người ninja tàng hình an chien tranh dau si", "assassin fight fighter", "assassin assassin fight fighter an chien tranh dau"),
    em!("✳", "asterisk", 7, "dấu hoa thị dấu hoa thị tám cánh dau hoa thi dau hoa thi tam canh", "* asterisk eight-spoked", "asterisk * asterisk eight-spoked dau hoa thi dau h"),
    em!("😮", "astonished", 1, "mặt mặt có miệng há miệng mở thông cảm mat mat co mieng ha mieng", "believe face forgot", "astonished believe face forgot mat mat co mieng ha"),
    em!("😲", "astonished_face", 1, "hoàn toàn kinh ngạc mặt mặt kinh ngạc sốc hoan toan kinh ngac mat", "astonished cost face", "astonished_face astonished cost face hoan toan kin"),
    em!("🌉", "at", 4, "cầu cây cầu về đêm đêm cau cay cau ve dem dem", "at bridge night", "at at bridge night cau cay cau ve dem dem cau cay "),
    em!("⚛", "atheist", 1, "biểu tượng nguyên tử người vô thần nguyên tử bieu tuong nguyen tu nguoi vo than nguyen tu", "atheist atom symbol", "atheist atheist atom symbol bieu tuong nguyen tu n"),
    em!("⛹", "athletic", 1, "bóng rổ cầu thủ bóng rổ ném sọt rổ người chơi bóng nhồi bóng quả bóng vận động viên vô địch bong ro cau thu bong ro nem sot ro", "athletic ball basketball", "athletic athletic ball basketball bong ro cau thu "),
    em!("🤾", "athletics", 6, "bắt bóng bóng bóng ném lốp bóng ném bóng người chơi bóng ném phát bóng thể thao vận động viên vận động viên bóng ném bat bong bong bong nem", "athletics ball catch", "athletics athletics ball catch bat bong bong bong "),
    em!("🏧", "atm", 5, "atm ký hiệu atm máy rút tiền ngân hàng tự động atm ky hieu atm may rut tien", "atm automated bank", "atm atm automated bank atm ky hieu atm may rut tie"),
    em!("🧲", "attraction", 6, "âm dương chữ u móng ngựa nam châm sức hút từ tính am duong chu u mong ngua", "attraction horseshoe magnet", "attraction attraction horseshoe magnet am duong ch"),
    em!("🍆", "aubergine", 5, "cà tím rau thực vật ca tim rau thuc vat", "aubergine eggplant vegetable", "aubergine aubergine eggplant vegetable ca tim rau "),
    em!("🛺", "auto", 7, "túc túc tuk tuk xe lam tuc tuc tuk tuk xe lam", "auto rickshaw tuk", "auto auto rickshaw tuk tuc tuc tuk tuk xe lam tuc "),
    em!("🚘", "automobile", 7, "đang tới ô tô ô tô đang tới xe hơi dang toi o to o to dang toi", "automobile car cars", "automobile automobile car cars dang toi o to o to "),
    em!("🚗", "automobile2", 7, "ô tô xe cộ o to xe co", "automobile car driving", "automobile2 automobile car driving o to xe co o to"),
    em!("🥮", "autumn", 6, "bánh bánh trung thu lễ hội mặt trăng mùa thu banh banh trung thu le hoi", "autumn cake festival", "autumn autumn cake festival banh banh trung thu le"),
    em!("🛘", "avalanche", 7, "đá động đất lở đất nguy hiểm núi thảm họa tuyết lở da dong dat lo dat", "avalanche danger disaster", "avalanche avalanche danger disaster da dong dat lo"),
    em!("🥑", "avocado", 6, "hoa quả quả bơ thức ăn hoa qua qua bo thuc an", "avocado food fruit", "avocado avocado food fruit hoa qua qua bo thuc an "),
    em!("🎖", "award", 5, "huân chương quân đội huy chương lễ kỷ niệm quân sự huan chuong quan doi huy chuong le ky niem", "award celebration medal", "award award celebration medal huan chuong quan doi"),
    em!("💨", "away", 2, "chạy chớp nhoáng hài hước lao lao đi chay chop nhoang hai huoc", "away cloud comic", "away away cloud comic chay chop nhoang hai huoc la"),
    em!("😃", "awesome", 1, "cười há to mặt mặt cười mắt mở to miệng cuoi ha to mat", "awesome big eyes", "awesome awesome big eyes cuoi ha to mat mat cuoi m"),
    em!("😞", "awful", 1, "mặt mặt thất vọng thất vọng mat mat that vong that vong", "awful blame dejected", "awful awful blame dejected mat mat that vong that "),
    em!("😬", "awk", 1, "mặt mặt nhăn nhó nhăn nhó mat mat nhan nho nhan nho", "awk awkward dentist", "awk awk awkward dentist mat mat nhan nho nhan nho "),
    em!("😐", "awkward", 1, "mặt mặt ngây ra bất động mặt trung lập trung lập mat mat ngay ra bat dong mat trung lap", "awkward blank deadpan", "awkward awkward blank deadpan mat mat ngay ra bat "),
    em!("🪓", "ax", 7, "bổ bổ đôi chặt chém gỗ rìu rìu nhỏ bo bo doi chat", "ax axe chop", "ax ax axe chop bo bo doi chat chem go riu riu nho "),
    em!("🍼", "babies", 5, "bình em bé mới sinh sinh sữa trẻ sơ sinh uống binh em be moi sinh", "babies baby birth", "babies babies baby birth binh em be moi sinh sinh "),
    em!("🪆", "babooshka", 7, "babooshka baboushka babushka búp bê búp bê lồng búp bê matryoshka lồng nhau nước nga babooshka baboushka babushka", "babooshka baboushka babushka", "babooshka babooshka baboushka babushka babooshka b"),
    em!("👶", "baby", 2, "trẻ con trẻ em trẻ sơ sinh tre con tre em tre so sinh", "babies baby children", "baby babies baby children tre con tre em tre so si"),
    em!("👼", "baby_angel", 2, "bé con mặt thiên thần thiên thần nhỏ truyện cổ tích tưởng tượng be con mat thien than", "angel baby church", "baby_angel angel baby church be con mat thien than"),
    em!("🐤", "baby_chick", 7, "chim gà gà con chim ga ga con", "animal baby bird", "baby_chick animal baby bird chim ga ga con chim ga"),
    em!("🚼", "baby_symbol", 7, "biểu tượng trẻ em thay đồ trẻ em bieu tuong tre em thay do tre em", "baby changing symbol", "baby_symbol baby changing symbol bieu tuong tre em"),
    em!("🤚", "back", 6, "giơ lên mu bàn tay mu bàn tay giơ lên gio len mu ban tay mu ban tay gio len", "back backhand hand", "back back backhand hand gio len mu ban tay mu ban "),
    em!("👇", "backhand", 7, "mu bàn tay ngón tay ngón trỏ ngón trỏ trái chỉ xuống tay trỏ mu ban tay ngon tay ngon tro", "backhand down finger", "backhand backhand down finger mu ban tay ngon tay "),
    em!("👈", "backhand_index_pointing_left", 7, "chỉ mu bàn tay ngón tay ngón trỏ ngón trỏ trái chỉ sang trái tay chi mu ban tay ngon tay", "backhand finger hand", "backhand_index_pointing_left backhand finger hand "),
    em!("👉", "backhand_index_pointing_right", 7, "chỉ mu bàn tay ngón tay ngón trỏ ngón trỏ trái chỉ sang phải tay chi mu ban tay ngon tay", "backhand finger hand", "backhand_index_pointing_right backhand finger hand"),
    em!("👆", "backhand_index_pointing_up", 7, "chỉ lên ngón tay ngón trỏ trái chỉ lên tay tay trái chi len ngon tay", "backhand finger hand", "backhand_index_pointing_up backhand finger hand ch"),
    em!("🎒", "backpack", 5, "ba lô đi học cặp trường túi ba lo di hoc cap truong", "backpack backpacking bag", "backpack backpack backpacking bag ba lo di hoc cap"),
    em!("🥾", "backpacking", 6, "cắm trại đi bộ đường dài du lịch bụi giày leo núi giày ống cam trai di bo duong dai du lich bui", "backpacking boot brown", "backpacking backpacking boot brown cam trai di bo "),
    em!("🥓", "bacon", 6, "thịt thịt xông khói thức ăn thit thit xong khoi thuc an", "bacon breakfast food", "bacon bacon breakfast food thit thit xong khoi thu"),
    em!("🧫", "bacteria", 6, "đĩa petri nhà sinh vật học nuôi cấy phòng thí nghiệm sinh vật học vi khuẩn dia petri nha sinh vat hoc nuoi cay", "bacteria biologist biology", "bacteria bacteria biologist biology dia petri nha "),
    em!("🦹", "bad", 6, "ác độc ác người nhân vật phản diện nhân vật siêu phản diện siêu năng lực tội phạm xấu xa ac doc ac nguoi", "bad criminal evil", "bad bad criminal evil ac doc ac nguoi nhan vat pha"),
    em!("📛", "badge", 2, "tên thẻ ten the", "badge name", "badge badge name ten the ten the"),
    em!("🦡", "badger", 6, "con lửng động vật lửng mật quấy rầy con lung dong vat lung mat", "animal badger honey", "badger animal badger honey con lung dong vat lung "),
    em!("🏸", "badminton", 5, "cầu lông kỹ thuật ghi trái cầu lông trò chơi vợt cau long ky thuat ghi trai cau long", "badminton birdie game", "badminton badminton birdie game cau long ky thuat "),
    em!("😚", "bae", 1, "hôn mắt mặt nhắm hon mat mat", "143 bae blush", "bae 143 bae blush hon mat mat nham hon mat mat"),
    em!("🛍", "bag", 7, "khách sạn mua sắm túi túi mua sắm khach san mua sam tui", "bag bags hotel", "bag bag bags hotel khach san mua sam tui tui mua s"),
    em!("🥯", "bagel", 6, "bánh mỳ vòng bánh vòng bữa sáng phết tiệm bánh banh my vong banh vong bua sang", "bagel bakery bread", "bagel bagel bakery bread banh my vong banh vong bu"),
    em!("🛅", "baggage", 7, "hành lý hành lý bỏ quên tủ khóa hanh ly hanh ly bo quen tu khoa", "baggage case left", "baggage baggage case left hanh ly hanh ly bo quen "),
    em!("🫩", "bags", 7, "buồn ngủ kiệt sức mặt có túi mắt mệt mỏi buon ngu kiet suc mat co tui mat", "bags bored exhausted", "bags bags bored exhausted buon ngu kiet suc mat co"),
    em!("🥖", "baguette", 6, "bánh mì que bánh mỳ pháp thức ăn banh mi que banh my phap", "baguette bread food", "baguette baguette bread food banh mi que banh my p"),
    em!("🪤", "bait", 7, "bẫy bẩy bẫy chuột mồi pho mát bay bay bay chuot", "bait cheese lure", "bait bait cheese lure bay bay bay chuot moi pho ma"),
    em!("🧁", "bakery", 6, "bánh ngọt bánh nướng nhỏ ngọt tiệm bánh tráng miệng banh ngot banh nuong nho ngot", "bakery cupcake dessert", "bakery bakery cupcake dessert banh ngot banh nuong"),
    em!("♎", "balance", 1, "cân cân đối công bằng cung hoàng đạo lá số tử vi thiên bình can can doi cong bang", "balance horoscope justice", "balance balance horoscope justice can can doi cong"),
    em!("⚖", "balance_scale", 1, "cân cân thăng bằng công lý cung hoàng đạo thăng bằng thiên bình can can thang bang cong ly", "balance justice libra", "balance_scale balance justice libra can can thang "),
    em!("🦲", "bald", 6, "cạo nhẵn hóa trị hói không có tóc trụi tóc cao nhan hoa tri hoi", "bald chemotherapy hair", "bald bald chemotherapy hair cao nhan hoa tri hoi k"),
    em!("⚾", "ball", 1, "bóng chày quả bóng thể thao bong chay qua bong the thao", "ball baseball sport", "ball ball baseball sport bong chay qua bong the th"),
    em!("🥿", "ballet", 6, "giày bệt giày búp bê giày đi trong nhà giày lười giay bet giay bup be giay di trong nha", "ballet comfy flat", "ballet ballet comfy flat giay bet giay bup be giay"),
    em!("🩰", "ballet_shoes", 7, "balê giày múa balê múa bale giay mua bale mua", "ballet dance shoes", "ballet_shoes ballet dance shoes bale giay mua bale"),
    em!("🎈", "balloon", 5, "bóng bay lễ kỷ niệm sinh nhật bong bay le ky niem sinh nhat", "balloon birthday celebrate", "balloon balloon birthday celebrate bong bay le ky "),
    em!("🗳", "ballot", 3, "hòm phiếu với lá phiếu lá phiếu thùng phiếu hom phieu voi la phieu la phieu thung phieu", "ballot box", "ballot ballot box hom phieu voi la phieu la phieu "),
    em!("🖊", "ballpoint", 3, "bút bút bi but but bi", "ballpoint pen", "ballpoint ballpoint pen but but bi but but bi"),
    em!("🎍", "bamboo", 5, "cây thông cây tre kiểu nhật bản lễ kỷ niệm trang trí cây thông cay thong cay tre kieu nhat ban", "bamboo celebration decoration", "bamboo bamboo celebration decoration cay thong cay"),
    em!("🍌", "banana", 5, "chuối hoa quả kali chuoi hoa qua kali", "banana fruit potassium", "banana banana fruit potassium chuoi hoa qua kali c"),
    em!("🪈", "band", 7, "âm nhạc ban nhạc ban nhạc diễu hành dàn nhạc giao hưởng máy ghi âm nhạc nhạc cụ nhạc cụ hơi bằng gỗ ống sáo ống tiêu sáo am nhac ban nhac ban nhac dieu hanh", "band fife flautist", "band band fife flautist am nhac ban nhac ban nhac "),
    em!("🤕", "bandage", 6, "băng đau mặt mặt đeo băng đầu vết thương bang dau mat", "bandage face head-bandage", "bandage bandage face head-bandage bang dau mat mat"),
    em!("🧕", "bandana", 6, "hijab khăn trùm đầu khăn vuông người phụ nữ quàng khăn trùm đầu tichel hijab khan trum dau khan vuong", "bandana head headscarf", "bandana bandana head headscarf hijab khan trum dau"),
    em!("❕", "bang", 7, "cảm thán chấm chấm than dấu dấu chấm than màu trắng mờ cam than cham cham than", "! bang exclamation", "bang ! bang exclamation cam than cham cham than da"),
    em!("‼", "bangbang", 7, "chấm câu chấm than dấu hai dấu chấm than cham cau cham than dau", "! !! bangbang", "bangbang ! !! bangbang cham cau cham than dau hai "),
    em!("🪕", "banjo", 7, "âm nhạc có dây đàn đàn banjo am nhac co day dan", "banjo music stringed", "banjo banjo music stringed am nhac co day dan dan "),
    em!("💶", "bank", 2, "euro hoá đơn tiền tiền giấy tiền giấy euro tiền tệ euro hoa don tien", "100 bank banknote", "bank 100 bank banknote euro hoa don tien tien giay"),
    em!("🏦", "bank2", 5, "ngân hàng tòa nhà ngan hang toa nha", "bank building", "bank2 bank building ngan hang toa nha ngan hang to"),
    em!("🎋", "banner", 5, "biểu ngữ cây cây tanabata kiểu nhật bản lễ kỷ niệm bieu ngu cay cay tanabata", "banner celebration japanese", "banner banner celebration japanese bieu ngu cay ca"),
    em!("🧼", "bar", 6, "bánh tắm vệ sinh xà phòng xà phòng bánh xát xà phòng banh tam ve sinh", "bar bathing clean", "bar bar bathing clean banh tam ve sinh xa phong xa"),
    em!("📊", "bar_chart", 2, "biểu đồ biểu đồ thanh đồ thị thanh bieu do bieu do thanh do thi", "bar chart data", "bar_chart bar chart data bieu do bieu do thanh do "),
    em!("🏋", "barbell", 5, "cử tạ nâng tạ người cử tạ người nâng tập luyện tập thể dục thanh tạ thể hình trọng lượng vận động viên cử tạ cu ta nang ta nguoi cu ta", "barbell bodybuilder deadlift", "barbell barbell bodybuilder deadlift cu ta nang ta"),
    em!("💇", "barber", 2, "cắt tóc làm đẹp người được cắt tóc phong cách salon thợ cắt tóc tỉa tóc tiệm tiệm cắt tóc vẻ đẹp cat toc lam dep nguoi duoc cat toc", "barber beauty chop", "barber barber beauty chop cat toc lam dep nguoi du"),
    em!("💈", "barber_pole", 2, "biển hiệu của thợ cắt tóc cắt tóc cột thợ cắt tóc bien hieu cua tho cat toc cat toc cot", "barber cut fresh", "barber_pole barber cut fresh bien hieu cua tho cat"),
    em!("🪾", "bare", 7, "cằn cỗi cây cây chết gỗ hạn hán mùa đông nhánh cây thân cây trần trụi lá can coi cay cay chet", "bare barren branches", "bare bare barren branches can coi cay cay chet go "),
    em!("👣", "barefoot", 2, "các dấu chân chân trần dấu chân in dấu quần áo cac dau chan chan tran dau chan", "barefoot clothing footprint", "barefoot barefoot clothing footprint cac dau chan "),
    em!("🤮", "barf", 6, "mặt nôn mửa nôn mửa ốm mat non mua non mua om", "barf ew face", "barf barf ew face mat non mua non mua om mat non m"),
    em!("🉐", "bargain", 7, "“mặc cả” chữ tượng hình nút tiếng nhật “mặc cả” tiếng nhật “mac ca” chu tuong hinh nut tieng nhat “mac ca”", "bargain button ideograph", "bargain bargain button ideograph “mac ca” chu "),
    em!("🍯", "barrel", 5, "hũ hũ mật ong mật ong ngọt hu hu mat ong mat ong", "barrel bear food", "barrel barrel bear food hu hu mat ong mat ong ngot"),
    em!("🚧", "barrier", 7, "công trường rào chắn cong truong rao chan", "barrier construction", "barrier barrier construction cong truong rao chan "),
    em!("🧢", "baseball", 6, "mũ mũ bóng chày mũ lưỡi trai mu mu bong chay mu luoi trai", "baseball bent billed", "baseball baseball bent billed mu mu bong chay mu l"),
    em!("🧺", "basket", 6, "cái giỏ dã ngoại giặt ủi trồng trọt cai gio da ngoai giat ui", "basket farming laundry", "basket basket farming laundry cai gio da ngoai gia"),
    em!("🏀", "basketball", 5, "bóng rổ quả bóng thể thao vòng bong ro qua bong the thao", "ball basketball hoop", "basketball ball basketball hoop bong ro qua bong t"),
    em!("🦇", "bat", 6, "dơi động vật ma cà rồng doi dong vat ma ca rong", "animal bat vampire", "bat animal bat vampire doi dong vat ma ca rong doi"),
    em!("🛁", "bath", 7, "bồn tắm tắm bon tam tam", "bath bathtub", "bath bath bathtub bon tam tam bon tam tam"),
    em!("👙", "bathing", 2, "áo tắm hai mảnh bể bơi bơi quần áo ao tam hai manh be boi boi", "bathing beach bikini", "bathing bathing beach bikini ao tam hai manh be bo"),
    em!("🪥", "bathroom", 7, "bàn chải bàn chải răng nha khoa phòng tắm răng sạch sẽ vệ sinh ban chai ban chai rang nha khoa", "bathroom brush clean", "bathroom bathroom brush clean ban chai ban chai ra"),
    em!("🔋", "battery", 3, "pin pin", "battery", "battery battery pin pin"),
    em!("😭", "bawling", 1, "buồn khóc mặt mặt khóc to nước mắt thổn thức buon khoc mat", "bawling cry crying", "bawling bawling cry crying buon khoc mat mat khoc "),
    em!("🎂", "bday", 5, "bánh bánh sinh nhật lễ kỷ niệm món tráng miệng ngọt sinh nhật tráng miệng banh banh sinh nhat le ky niem", "bday birthday cake", "bday bday birthday cake banh banh sinh nhat le ky "),
    em!("🌞", "beach", 4, "bãi biển mặt mặt trời mặt trời có hình mặt người sáng thời tiết bai bien mat mat troi", "beach bright day", "beach beach bright day bai bien mat mat troi mat t"),
    em!("🏖", "beach_with_umbrella", 5, "bãi biển bãi biển với chiếc ô ô bai bien bai bien voi chiec o o", "beach umbrella", "beach_with_umbrella beach umbrella bai bien bai bi"),
    em!("🛙", "beacon", 7, "ánh sáng biển đèn biển điều hướng giác ngộ hàng hải hướng dẫn hy vọng tín hiệu anh sang bien den bien", "beacon enlightenment guidance", "beacon beacon enlightenment guidance anh sang bien"),
    em!("📿", "beads", 2, "hạt lời cầu nguyện quần áo tôn giáo tràng hạt vòng cổ hat loi cau nguyen quan ao", "beads clothing necklace", "beads beads clothing necklace hat loi cau nguyen q"),
    em!("😁", "beaming", 1, "cười cười nhe răng và mắt cười mắt mặt cuoi cuoi nhe rang va mat cuoi mat", "beaming eye eyes", "beaming beaming eye eyes cuoi cuoi nhe rang va mat"),
    em!("🫛", "beans", 7, "đậu đậu hà lan đậu nành quả đậu rau vỏ dau dau ha lan dau nanh", "beans beanstalk edamame", "beans beans beanstalk edamame dau dau ha lan dau n"),
    em!("🫘", "beans2", 7, "cây họ đậu hạt đậu thận thức ăn cay ho dau hat dau than", "beans food kidney", "beans2 beans food kidney cay ho dau hat dau than t"),
    em!("🐻", "bear", 7, "động vật gầm gấu gấu xám mặt mật ong dong vat gam gau", "animal bear face", "bear animal bear face dong vat gam gau gau xam mat"),
    em!("🧔", "beard", 6, "người người đàn ông có râu râu nguoi nguoi dan ong co rau rau", "beard bearded person", "beard beard bearded person nguoi nguoi dan ong co "),
    em!("⛎", "bearer", 1, "con rắn cung hoàng đạo người mang rắn xà phu con ran cung hoang dao nguoi mang", "bearer ophiuchus serpent", "bearer bearer ophiuchus serpent con ran cung hoang"),
    em!("🪘", "beat", 7, "conga đập nhạc cụ nhịp trống trống dài conga dap nhac cu", "beat conga drum", "beat beat conga drum conga dap nhac cu nhip trong "),
    em!("💓", "beating", 2, "dao động đập nhịp tim trái tim đang đập dao dong dap nhip tim", "143 beating cardio", "beating 143 beating cardio dao dong dap nhip tim t"),
    em!("🪷", "beauty", 7, "ấn độ ấn độ giáo hoa hoa sen phật giáo sự tinh khiết việt nam an do an do giao hoa", "beauty buddhism calm", "beauty beauty buddhism calm an do an do giao hoa h"),
    em!("🦫", "beaver", 6, "động vật hải ly răng xây đập dong vat hai ly rang", "animal beaver dam", "beaver animal beaver dam dong vat hai ly rang xay "),
    em!("🫴", "beckon", 7, "bàn tay có lòng bàn tay hướng lên bắt đến mời gọi vẫy gọi ban tay co long ban tay huong len bat den", "beckon catch come", "beckon beckon catch come ban tay co long ban tay h"),
    em!("😴", "bed", 1, "không quan tâm mặt mặt đang ngủ mệt mỏi ngủ ngủ ngoan sao cũng được zzz khong quan tam mat mat dang ngu", "bed bedtime face", "bed bed bedtime face khong quan tam mat mat dang n"),
    em!("🛏", "bed2", 7, "giường khách sạn ngủ giuong khach san ngu", "bed hotel sleep", "bed2 bed hotel sleep giuong khach san ngu giuong k"),
    em!("🥱", "bedtime", 6, "buồn ngủ chán không quan tâm mặt đang ngáp mặt ngáp mệt mỏi ngáp ngủ thôi sao cũng được buon ngu chan khong quan tam", "bedtime bored face", "bedtime bedtime bored face buon ngu chan khong qua"),
    em!("🍺", "beer", 5, "bia cốc đồ uống quán bar bia coc do uong", "alcohol ale bar", "beer alcohol ale bar bia coc do uong quan bar bia "),
    em!("🫜", "beet", 7, "củ cải củ cải đường rau rễ vườn cu cai cu cai duong rau", "beet food garden", "beet beet food garden cu cai cu cai duong rau re v"),
    em!("🪲", "beetle", 7, "bọ bọ cánh cứng côn trùng động vật bo bo canh cung con trung", "animal beetle bug", "beetle animal beetle bug bo bo canh cung con trung"),
    em!("😕", "befuddled", 1, "bối rối mặt mặt bối rối boi roi mat mat boi roi", "befuddled confused confusing", "befuddled befuddled confused confusing boi roi mat"),
    em!("🥺", "begging", 6, "lòng thương mặt cầu xin mắt cún con xin xỏ long thuong mat cau xin mat cun con", "begging big eyes", "begging begging big eyes long thuong mat cau xin m"),
    em!("🔰", "beginner", 3, "hình v ký hiệu của nhật cho người mới bắt đầu lá người mới bắt đầu nhật hinh v ky hieu cua nhat cho nguoi moi bat dau la", "beginner chevron green", "beginner beginner chevron green hinh v ky hieu cua"),
    em!("⛅", "behind", 1, "mặt trời mặt trời sau đám mây mây mat troi mat troi sau dam may may", "behind cloud cloudy", "behind behind cloud cloudy mat troi mat troi sau d"),
    em!("🛎", "bell", 7, "chuông chuông gọi phục vụ khách sạn chuong chuong goi phuc vu khach san", "bell bellhop hotel", "bell bell bellhop hotel chuong chuong goi phuc vu "),
    em!("🔔", "bell2", 3, "cái chuông giờ nghỉ nhà thờ cai chuong gio nghi nha tho", "bell break church", "bell2 bell break church cai chuong gio nghi nha th"),
    em!("🫑", "bell_pepper", 7, "ớt ớt chuông rau thức ăn ot ot chuong rau", "bell capsicum food", "bell_pepper bell capsicum food ot ot chuong rau th"),
    em!("🔕", "bell_with_slash", 3, "cấm chuông chuông với dấu gạch chéo im lặng tắt tiếng cam chuong chuong voi dau gach cheo", "bell forbidden mute", "bell_with_slash bell forbidden mute cam chuong chu"),
    em!("🫃", "belly", 7, "bụng bầu căng phồng có thai người đàn ông mang bầu no đủ bung bau cang phong co thai", "belly bloated full", "belly belly bloated full bung bau cang phong co th"),
    em!("♭", "bemolle", 1, "âm nhạc giáng nốt am nhac giang not", "bemolle flat music", "bemolle bemolle flat music am nhac giang not am nh"),
    em!("🦵", "bent", 6, "chân chân chân tay đá gập chân chan chan chan tay", "bent foot kick", "bent bent foot kick chan chan chan tay da gap chan"),
    em!("🍱", "bento", 5, "cơm bento hộp hộp cơm bento com bento hop hop com bento", "bento box food", "bento bento box food com bento hop hop com bento c"),
    em!("🫐", "berries", 7, "hoa quả màu xanh quả mọng quả việt quất thực phẩm hoa qua mau xanh qua mong", "berries berry bilberry", "berries berries berry bilberry hoa qua mau xanh qu"),
    em!("🍓", "berry", 5, "dâu tây quả mọng trái cây dau tay qua mong trai cay", "berry fruit strawberry", "berry berry fruit strawberry dau tay qua mong trai"),
    em!("💜", "bestest", 2, "tím trái tim tím tim trai tim tim", "143 bestest emotion", "bestest 143 bestest emotion tim trai tim tim tim t"),
    em!("👯", "bestie", 2, "bản sao bạn tâm giao bạn thân bộ đôi những người đeo tai thỏ phụ nữ đeo tai thỏ sinh đôi tai thỏ tiệc tùng vũ công ban sao ban tam giao ban than", "bestie bff bunny", "bestie bestie bff bunny ban sao ban tam giao ban t"),
    em!("🧃", "beverage", 6, "đồ uống hộp ngọt nước ép ống hút do uong hop ngot", "beverage box juice", "beverage beverage box juice do uong hop ngot nuoc "),
    em!("👥", "bff", 2, "bóng các bóng tượng bán thân tượng bán thân bong cac bong tuong ban than tuong ban than", "bff bust busts", "bff bff bust busts bong cac bong tuong ban than tu"),
    em!("🚳", "bicycle", 7, "bị cấm bị nghiêm cấm cấm xe đạp không xe đạp bi cam bi nghiem cam cam xe dap", "bicycle bicycles bike", "bicycle bicycle bicycles bike bi cam bi nghiem cam"),
    em!("🚲", "bicycle2", 7, "xe cộ xe đạp xe co xe dap", "bicycle bike class", "bicycle2 bicycle bike class xe co xe dap xe co xe "),
    em!("🫈", "bigfoot", 7, "chân to khổng lồ người rừng người tuyết nhiều lông rừng sinh vật bí ẩn yeti chan to khong lo nguoi rung", "bigfoot cryptid forest", "bigfoot bigfoot cryptid forest chan to khong lo ng"),
    em!("🔐", "bike", 3, "bảo mật chìa đóng khóa khóa với chìa bao mat chia dong", "bike closed key", "bike bike closed key bao mat chia dong khoa khoa v"),
    em!("💲", "billion", 2, "đô la ký hiệu đô la đậm tiền tiền tệ do la ky hieu do la dam tien", "billion cash charge", "billion billion cash charge do la ky hieu do la da"),
    em!("🚤", "billionaire", 7, "thuyền xuồng cao tốc thuyen xuong cao toc", "billionaire boat lake", "billionaire billionaire boat lake thuyen xuong cao"),
    em!("🚮", "bin", 7, "ký hiệu bỏ rác vào thùng thùng rác xả rác ky hieu bo rac vao thung thung rac xa rac", "bin litter litterbin", "bin bin litter litterbin ky hieu bo rac vao thung "),
    em!("☣", "biohazard", 1, "ký hiệu nguy hiểm sinh học ky hieu nguy hiem sinh hoc", "biohazard sign", "biohazard biohazard sign ky hieu nguy hiem sinh ho"),
    em!("🧬", "biologist", 6, "adn di truyền gien nhà sinh vật học sự sống tiến hóa adn di truyen gien", "biologist dna evolution", "biologist biologist dna evolution adn di truyen gi"),
    em!("🐦", "bird", 7, "chim động vật chim dong vat", "animal bird ornithology", "bird animal bird ornithology chim dong vat chim do"),
    em!("🎁", "birthday", 5, "gói quà hộp lễ kỷ niệm quà quà tặng goi qua hop le ky niem", "birthday bow box", "birthday birthday bow box goi qua hop le ky niem q"),
    em!("🦬", "bison", 6, "bò rừng đàn động vật trâu bo rung dan dong vat", "animal bison buffalo", "bison animal bison buffalo bo rung dan dong vat tr"),
    em!("🦟", "bite", 6, "bệnh con muỗi côn trùng đốt muỗi sốt sốt rét vi rút benh con muoi con trung", "bite disease fever", "bite bite disease fever benh con muoi con trung do"),
    em!("🔲", "black", 3, "hình học hình vuông nút nút hình vuông màu đen hinh hoc hinh vuong nut", "black button geometric", "black black button geometric hinh hoc hinh vuong n"),
    em!("⚫", "black_circle", 1, "hình học hình tròn hình tròn màu đen hinh hoc hinh tron hinh tron mau den", "black circle geometric", "black_circle black circle geometric hinh hoc hinh "),
    em!("🏴", "black_flag", 5, "cờ đen vẫy co den vay", "black flag waving", "black_flag black flag waving co den vay co den vay"),
    em!("🖤", "black_heart", 3, "đen điều ác tim đen xấu den dieu ac tim den", "black evil heart", "black_heart black evil heart den dieu ac tim den x"),
    em!("⬛", "black_large_square", 3, "hình học hình vuông hình vuông lớn màu đen hinh hoc hinh vuong hinh vuong lon mau den", "black geometric large", "black_large_square black geometric large hinh hoc "),
    em!("◾", "black_medium_small_square", 7, "hình học hình vuông hình vuông nhỏ vừa màu đen hinh hoc hinh vuong hinh vuong nho vua mau den", "black geometric medium-small", "black_medium_small_square black geometric medium-s"),
    em!("◼", "black_medium_square", 7, "hình học hình vuông hình vuông trung bình màu đen hinh hoc hinh vuong hinh vuong trung binh mau den", "black geometric medium", "black_medium_square black geometric medium hinh ho"),
    em!("✒", "black_nib", 7, "bút bút mực ngòi ngòi bút đen but but muc ngoi", "black nib pen", "black_nib black nib pen but but muc ngoi ngoi but "),
    em!("▪", "black_small_square", 7, "hình học hình màu đen hình vuông hình vuông màu đen hình vuông nhỏ màu đen hinh hoc hinh mau den hinh vuong", "black geometric small", "black_small_square black geometric small hinh hoc "),
    em!("🛼", "blades", 7, "con lăn giày trượt giày trượt patin thể thao trượt patin con lan giay truot giay truot patin", "blades roller skate", "blades blades roller skate con lan giay truot giay"),
    em!("🩸", "bleed", 7, "chấn thương chu kỳ kinh nguyệt giọt máu hiến máu thuốc y tế chan thuong chu ky kinh nguyet giot mau", "bleed blood donation", "bleed bleed blood donation chan thuong chu ky kinh"),
    em!("⛪", "bless", 1, "cầu nguyện cây thánh giá đạo cơ đốc nhà thờ tôn giáo cau nguyen cay thanh gia dao co doc", "bless chapel christian", "bless bless chapel christian cau nguyen cay thanh "),
    em!("🫷", "block", 7, "bàn tay bàn tay đẩy sang trái chặn chờ đập tay đẩy dừng dừng lại sang trái thôi từ chối ban tay ban tay day sang trai chan", "block five halt", "block block five halt ban tay ban tay day sang tra"),
    em!("👱", "blond", 2, "người tóc vàng hoe tóc vàng hoe nguoi toc vang hoe toc vang hoe", "blond blond-haired human", "blond blond blond-haired human nguoi toc vang hoe "),
    em!("🧛", "blood", 6, "bất tử đáng sợ dracula halloween hóa trang ma cà rồng máu răng nanh siêu nhiên xác sống bat tu dang so dracula", "blood dracula fangs", "blood blood dracula fangs bat tu dang so dracula h"),
    em!("🪻", "bloom", 7, "bluebonnet bụi hoa cây đậu lupin hoa hoa dạ lan hương hoa len mũ xanh hoa mõm sói hoa oải hương hoa tiên ông hoa tử đinh hương lục bình màu chàm mùa xuân oải hương tím bluebonnet bui hoa cay", "bloom bluebonnet flower", "bloom bloom bluebonnet flower bluebonnet bui hoa c"),
    em!("🌼", "blossom", 4, "bồ công anh hoa thực vật bo cong anh hoa thuc vat", "blossom buttercup dandelion", "blossom blossom buttercup dandelion bo cong anh ho"),
    em!("👚", "blouse", 2, "nữ quần áo quần áo nữ nu quan ao quan ao nu", "blouse clothes clothing", "blouse blouse clothes clothing nu quan ao quan ao "),
    em!("🌬", "blow", 4, "đám mây gió khuôn mặt gió mặt thổi dam may gio khuon mat gio", "blow cloud face", "blow blow cloud face dam may gio khuon mat gio mat"),
    em!("🐡", "blowfish", 7, "cá cá bơn cá nóc động vật ca ca bon ca noc", "animal blowfish fish", "blowfish animal blowfish fish ca ca bon ca noc don"),
    em!("🤯", "blown", 6, "bị sốc đầu nổ tung nổ bi soc dau no tung no", "blown explode exploding", "blown blown explode exploding bi soc dau no tung n"),
    em!("🩵", "blue", 7, "143 cảm xúc đặc biệt dễ thương thích trái tim trái tim màu xanh dương nhạt xanh dương nhạt xanh lơ xanh mòng két yêu 143 cam xuc dac biet", "143 blue cute", "blue 143 blue cute 143 cam xuc dac biet de thuong "),
    em!("📘", "blue_book", 2, "sách sách màu lam xanh lam sach sach mau lam xanh lam", "blue book education", "blue_book blue book education sach sach mau lam xa"),
    em!("🔵", "blue_circle", 3, "hình học hình tròn hình tròn màu lam màu lam hinh hoc hinh tron hinh tron mau lam", "blue circle geometric", "blue_circle blue circle geometric hinh hoc hinh tr"),
    em!("💙", "blue_heart", 2, "màu lam trái tim màu lam mau lam trai tim mau lam", "143 blue emotion", "blue_heart 143 blue emotion mau lam trai tim mau l"),
    em!("🟦", "blue_square", 7, "hình vuông hình vuông màu xanh da trời màu lam màu xanh da trời ô vuông hinh vuong hinh vuong mau xanh da troi mau lam", "blue square", "blue_square blue square hinh vuong hinh vuong mau "),
    em!("📀", "bluray", 2, "chuẩn đĩa quang đĩa dvd máy tính quang chuan dia quang dia dvd", "blu-ray cd computer", "bluray blu-ray cd computer chuan dia quang dia dvd"),
    em!("😊", "blush", 1, "cười mỉm đỏ mặt hài lòng mắt mặt mặt tươi cười với đôi mắt biết cười mỉm cười vui mừng cuoi mim do mat hai long", "blush eye eyes", "blush blush eye eyes cuoi mim do mat hai long mat "),
    em!("🐗", "boar", 7, "động vật lợn lợn rừng dong vat lon lon rung", "animal boar pig", "boar animal boar pig dong vat lon lon rung dong va"),
    em!("🛹", "board", 7, "ván ván trượt van van truot", "board skate skateboard", "board board skate skateboard van van truot van van"),
    em!("🛶", "boat", 7, "thuyền xuồng thuyen xuong", "boat canoe", "boat boat canoe thuyen xuong thuyen xuong"),
    em!("🧋", "boba", 6, "bong bóng ngọc trai sữa trà trân châu bong bong ngoc trai sua trasua", "boba bubble food", "boba boba bubble food bong bong ngoc trai sua tra "),
    em!("👁", "body", 7, "cơ thể mắt một mắt co the mat mot mat", "1 body eye", "body 1 body eye co the mat mot mat co the mat mot "),
    em!("🥬", "bok", 6, "cải bắp cải thìa cải xoăn rau diếp salat xanh lá cai bap cai thia cai xoan", "bok burgers cabbage", "bok bok burgers cabbage cai bap cai thia cai xoan "),
    em!("🎥", "bollywood", 5, "bollywood hollywood máy quay phim phim rạp chiếu phim bollywood hollywood may quay phim", "bollywood camera cinema", "bollywood bollywood camera cinema bollywood hollyw"),
    em!("🔩", "bolt", 3, "bu lông đai ốc đai ốc và bu lông dụng cụ bu long dai oc dai oc va bu long", "bolt home improvement", "bolt bolt home improvement bu long dai oc dai oc v"),
    em!("💥", "bomb", 2, "bom bùng nổ hài hước nổ va chạm bom bung no hai huoc", "bomb boom collide", "bomb bomb boom collide bom bung no hai huoc no va "),
    em!("💣", "bomb2", 2, "bom hài hước nguy hiểm nổ bom hai huoc nguy hiem", "bomb boom comic", "bomb2 bomb boom comic bom hai huoc nguy hiem no bo"),
    em!("🦴", "bone", 6, "bộ xương chó xương xương đòn bo xuong cho xuong", "bone bones dog", "bone bone bones dog bo xuong cho xuong xuong don b"),
    em!("🩻", "bones", 7, "bác sĩ bộ xương x-quang xương y tế bac si bo xuong x-quang", "bones doctor medical", "bones bones doctor medical bac si bo xuong x-quang"),
    em!("👻", "boo", 2, "ma mặt quái vật sinh vật truyện cổ tích tưởng tượng ma mat quai vat", "boo creature excited", "boo boo creature excited ma mat quai vat sinh vat "),
    em!("📚", "book", 2, "đọc học tập sách thư viện tri thức trường học doc hoc tap sach", "book books education", "book book books education doc hoc tap sach thu vie"),
    em!("🔖", "bookmark", 3, "đánh dấu đánh dấu trang danh dau danh dau trang", "bookmark mark", "bookmark bookmark mark danh dau danh dau trang dan"),
    em!("📑", "bookmark_tabs", 2, "đánh dấu dấu trang tab tab dấu trang danh dau dau trang tab", "bookmark mark marker", "bookmark_tabs bookmark mark marker danh dau dau tr"),
    em!("🎆", "boom", 5, "giải trí lễ kỷ niệm pháo hoa giai tri le ky niem phao hoa", "boom celebration entertainment", "boom boom celebration entertainment giai tri le ky"),
    em!("🪃", "boomerang", 7, "australia bật lại boomerang bumơrang dội lại thổ dân vũ khí australia bat lai boomerang", "boomerang rebound repercussion", "boomerang boomerang rebound repercussion australia"),
    em!("👢", "boot", 2, "bốt giày giày bốt nữ phụ nữ quần áo bot giay giay bot nu", "boot clothes clothing", "boot boot clothes clothing bot giay giay bot nu ph"),
    em!("😒", "bored", 1, "buồn không vui mặt buon khong vui mat", "... bored face", "bored ... bored face buon khong vui mat buon khong"),
    em!("😏", "boss", 1, "cười khẩy mặt mặt cười khẩy cuoi khay mat mat cuoi khay", "boss dapper face", "boss boss dapper face cuoi khay mat mat cuoi khay "),
    em!("🧴", "bottle", 6, "chai sữa dưỡng da dầu gội kem chống nắng kem dưỡng ẩm sữa dưỡng da chai sua duong da dau goi kem chong nang", "bottle lotion moisturizer", "bottle bottle lotion moisturizer chai sua duong da"),
    em!("🍾", "bottle_with_popping_cork", 5, "bật ra chai chai rượu với nút gỗ bật ra đồ uống nút gỗ quán bar bat ra chai chai ruou voi nut go bat ra", "bar bottle cork", "bottle_with_popping_cork bar bottle cork bat ra ch"),
    em!("🪨", "boulder", 7, "đá hòn đá nặng rắn tảng đá da hon da nang", "boulder heavy rock", "boulder boulder heavy rock da hon da nang ran tang"),
    em!("💐", "bouquet", 2, "bó hoa cây hẹn hò hoa kỷ niệm lãng mạn sinh nhật tình yêu bo hoa cay hen ho", "anniversary birthday bouquet", "bouquet anniversary birthday bouquet bo hoa cay he"),
    em!("🥣", "bowl", 6, "bát bữa sáng cháo ngũ cốc thìa yến mạch bat bua sang chao", "bowl breakfast cereal", "bowl bowl breakfast cereal bat bua sang chao ngu c"),
    em!("🎳", "bowling", 5, "bowling quả bóng trò chơi bowling qua bong tro choi", "ball bowling game", "bowling ball bowling game bowling qua bong tro cho"),
    em!("🗃", "box", 3, "hộp hộp đựng hồ sơ tệp thẻ hop hop dung ho so tep", "box card file", "box box card file hop hop dung ho so tep the hop h"),
    em!("🥊", "boxing", 6, "găng tay găng tay quyền anh quyền anh gang tay gang tay quyen anh quyen anh", "boxing glove", "boxing boxing glove gang tay gang tay quyen anh qu"),
    em!("👦", "boy", 2, "cậu bé con trai cau be con trai", "boy bright-eyed child", "boy boy bright-eyed child cau be con trai cau be c"),
    em!("🦕", "brachiosaurus", 6, "khủng long chân thằn lằn khủng long to ăn cây cối thằn lằn hai óc uyển long khung long chan than lan khung long to an cay coi than lan hai oc", "brachiosaurus brontosaurus dinosaur", "brachiosaurus brachiosaurus brontosaurus dinosaur "),
    em!("🧠", "brain", 6, "não thông minh nao thong minh", "brain intelligent smart", "brain brain intelligent smart nao thong minh nao t"),
    em!("🤓", "brainy", 6, "bốn mắt chuyên gia đam mê mặt mặt mọt sách mọt sách thông minh bon mat chuyen gia dam me", "brainy clever expert", "brainy brainy clever expert bon mat chuyen gia dam"),
    em!("🪹", "branch", 7, "làm tổ tổ trống rỗng lam to to trong rong", "branch empty home", "branch branch empty home lam to to trong rong lam "),
    em!("🪊", "brass", 7, "âm nhạc buồn đồng jazz nhạc cụ trượt am nhac buon dong", "brass instrument jazz", "brass brass instrument jazz am nhac buon dong jazz"),
    em!("🥐", "bread", 6, "bánh móng ngựa bánh mỳ bánh sừng bò pháp thức ăn banh mong ngua banh my banh sung bo", "bread breakfast crescent", "bread bread breakfast crescent banh mong ngua banh"),
    em!("🍞", "bread2", 5, "bánh mì bánh mì nướng lúa mì ngũ cốc nhà hàng ổ bánh mì thực phẩm tinh bột banh mi banh mi nuong lua mi", "bread carbs food", "bread2 bread carbs food banh mi banh mi nuong lua "),
    em!("💔", "break", 2, "bị vỡ buồn cô đơn trái tim tan vỡ vỡ bi vo buon co don", "break broken crushed", "break break broken crushed bi vo buon co don trai "),
    em!("🍴", "breakfast", 5, "ăn ăn sáng bữa sáng bữa tối bữa trưa cho ăn dao dĩa đồ ăn đói nấu ăn ngon ngon miệng nhà hàng an an sang bua sang", "breakfast breaky cooking", "breakfast breakfast breaky cooking an an sang bua "),
    em!("🫫", "breaking", 7, "sự căng thẳng sự che giấu sự chuyển hoá sự hé lộ sự kiên cường sự sụp đổ sự tan vỡ su cang thang su che giau su chuyen hoa", "breaking crumbling masking", "breaking breaking crumbling masking su cang thang "),
    em!("🤱", "breast_feeding", 6, "cho bú cho con bú em bé nuôi con bằng sữa mẹ vú cho bu cho con bu em be", "baby breast breast-feeding", "breast_feeding baby breast breast-feeding cho bu c"),
    em!("🫁", "breath", 7, "cơ quan hít vào hô hấp hơi thở phổi thở thở ra co quan hit vao ho hap", "breath breathe exhalation", "breath breath breathe exhalation co quan hit vao h"),
    em!("🫖", "brew", 7, "ấm trà đồ uống thực phẩm trà ủ am tra do uong thuc pham", "brew drink food", "brew brew drink food am tra do uong thuc pham tra "),
    em!("🧱", "brick", 6, "đất sét gạch tường vữa dat set gach tuong", "brick bricks clay", "brick brick bricks clay dat set gach tuong vua dat"),
    em!("💼", "briefcase", 2, "cặp tài liệu văn phòng cap tai lieu van phong", "briefcase office", "briefcase briefcase office cap tai lieu van phong "),
    em!("🩲", "briefs", 7, "bộ đồ bơi bộ đồ tắm một mảnh quần lót bo do boi bo do tam mot manh", "bathing briefs one-piece", "briefs bathing briefs one-piece bo do boi bo do ta"),
    em!("🔆", "bright", 3, "độ sáng nút sáng sáng do sang nut sang sang", "bright brightness button", "bright bright brightness button do sang nut sang s"),
    em!("👧", "brighteyed", 2, "bím tóc cô gái con gái cung hoàng đạo trẻ xử nữ bim toc co gai con gai", "bright-eyed child daughter", "brighteyed bright-eyed child daughter bim toc co g"),
    em!("🔅", "brightness", 3, "độ sáng mờ nút mờ thấp do sang mo nut mo", "brightness button dim", "brightness brightness button dim do sang mo nut mo"),
    em!("🫝", "brine", 7, "dưa chuột dưa chuột bao tử gia vị lên men nước muối rắc rối tương ớt ngọt dua chuot dua chuot bao tu gia vi", "brine condiment cucumber", "brine brine condiment cucumber dua chuot dua chuot"),
    em!("🛜", "broadband", 7, "băng thông rộng bộ định tuyến điện thoại thông minh hotspot internet kết nối không dây mạng mạng lan máy tính wifi bang thong rong bo dinh tuyen dien thoai thong minh", "broadband computer connectivity", "broadband broadband computer connectivity bang tho"),
    em!("🥦", "broccoli", 6, "bông cải xanh cải bắp dại hoa lơ xúp lơ xanh bong cai xanh cai bap dai hoa lo", "broccoli cabbage wild", "broccoli broccoli cabbage wild bong cai xanh cai b"),
    em!("🧹", "broom", 6, "cây chổi làm sạch phù thủy quét quét dọn cay choi lam sach phu thuy", "broom cleaning sweeping", "broom broom cleaning sweeping cay choi lam sach ph"),
    em!("🤎", "brown", 6, "màu nâu trái tim trái tim màu nâu mau nau trai tim trai tim mau nau", "143 brown heart", "brown 143 brown heart mau nau trai tim trai tim ma"),
    em!("🟤", "brown_circle", 7, "hình tròn hình tròn màu nâu màu nâu vòng tròn hinh tron hinh tron mau nau mau nau", "brown circle", "brown_circle brown circle hinh tron hinh tron mau "),
    em!("🟫", "brown_square", 7, "hình vuông hình vuông màu nâu màu nâu ô vuông hinh vuong hinh vuong mau nau mau nau", "brown square", "brown_square brown square hinh vuong hinh vuong ma"),
    em!("🧥", "brr", 6, "áo choàng áo khoác lạnh ao choang ao khoac lanh", "brr bundle coat", "brr brr bundle coat ao choang ao khoac lanh ao cho"),
    em!("💩", "bs", 2, "chất thải đống phân hài hước khuôn mặt phân quái vật chat thai dong phan hai huoc", "bs comic doo", "bs bs comic doo chat thai dong phan hai huoc khuon"),
    em!("🫧", "bubble", 7, "bong bóng dưới nước ợ hơi sạch sẽ xà phòng bong bong duoi nuoc o hoi", "bubble bubbles burp", "bubble bubble bubbles burp bong bong duoi nuoc o h"),
    em!("🪣", "bucket", 7, "thùng thùng to xô thung thung to xo", "bucket cask pail", "bucket bucket cask pail thung thung to xo thung th"),
    em!("💂", "buckingham", 2, "bảo vệ cung điện buckingham london mũ bảo hiểm bao ve cung dien buckingham london", "buckingham guard helmet", "buckingham buckingham guard helmet bao ve cung die"),
    em!("☸", "buddhist", 1, "bánh xe đạo phật pháp pháp luân phật giáo tôn giáo banh xe dao phat phap", "buddhist dharma religion", "buddhist buddhist dharma religion banh xe dao phat"),
    em!("🐛", "bug", 7, "bọ côn trùng động vật vườn bo con trung dong vat", "animal bug garden", "bug animal bug garden bo con trung dong vat vuon b"),
    em!("👷", "build", 2, "công nhân công nhân xây dựng mũ mũ bảo hiểm sửa chữa tu sửa xây dựng cong nhan cong nhan xay dung mu", "build construction fix", "build build construction fix cong nhan cong nhan x"),
    em!("🏪", "building", 5, "cửa hàng cửa hàng tiện lợi tiện lợi cua hang cua hang tien loi tien loi", "24 building convenience", "building 24 building convenience cua hang cua hang"),
    em!("🏗", "building_construction", 5, "cần cẩu công trường xây dựng xây dựng can cau cong truong xay dung xay dung", "building construction crane", "building_construction building construction crane "),
    em!("💡", "bulb", 2, "ánh sáng bóng đèn điện hài hước ý tưởng anh sang bong den dien idea", "bulb comic electric", "bulb bulb comic electric anh sang bong den dien ha"),
    em!("🎯", "bull", 5, "hồng tâm mục tiêu phi tiêu trò chơi trúng đích hong tam muc tieu phi tieu", "bull bullseye dart", "bull bull bullseye dart hong tam muc tieu phi tieu"),
    em!("🚅", "bullet", 7, "đường sắt tàu cao tốc nhật bản tàu hỏa tàu viên đạn tốc độ viên đạn duong sat tau cao toc nhat ban tau hoa", "bullet high-speed nose", "bullet bullet high-speed nose duong sat tau cao to"),
    em!("🧣", "bundle", 6, "cổ khăn quàng lạnh ủ ấm co khan quang lanh", "bundle cold neck", "bundle bundle cold neck co khan quang lanh u am co"),
    em!("🛟", "buoy", 7, "an toàn cấp cứu cứu hộ phao cứu sinh phao nổi phương tiện cứu hộ an toan cap cuu cuu ho", "buoy float life", "buoy buoy float life an toan cap cuu cuu ho phao c"),
    em!("🍔", "burger", 5, "bánh hamburger bánh kẹp banh hamburger banh kep", "burger eat fast", "burger burger eat fast banh hamburger banh kep ban"),
    em!("🌯", "burrito", 4, "bánh burrito bánh mexico banh burrito banh mexico", "burrito mexican wrap", "burrito burrito mexican wrap banh burrito banh mex"),
    em!("🪏", "bury", 7, "đào lỗ thuổng xẻng xúc dao lo thuong", "bury dig garden", "bury bury dig garden dao lo thuong xeng xuc dao lo"),
    em!("🚏", "bus", 7, "điểm dừng xe buýt dừng lại xe buýt diem dung xe buyt dung lai xe buyt", "bus busstop stop", "bus bus busstop stop diem dung xe buyt dung lai xe"),
    em!("🚌", "bus2", 7, "trường học xe buýt xe cộ truong hoc xe buyt xe co", "bus school vehicle", "bus2 bus school vehicle truong hoc xe buyt xe co t"),
    em!("🈺", "business", 7, "“mở cửa kinh doanh” chữ tượng hình nút tiếng nhật “mở cửa kinh doanh” tiếng nhật “mo cua kinh doanh” chu tuong hinh nut tieng nhat “mo cua kinh doanh”", "business button ideograph", "business business button ideograph “mo cua kinh "),
    em!("👤", "bust", 2, "bóng bóng tượng bán thân tượng bán thân bong bong tuong ban than tuong ban than", "bust mysterious shadow", "bust bust mysterious shadow bong bong tuong ban th"),
    em!("🧈", "butter", 6, "bơ bơ sữa bo bo sua", "butter dairy", "butter butter dairy bo bo sua bo bo sua"),
    em!("🦋", "butterfly", 6, "bướm côn trùng đẹp buom con trung dep", "butterfly insect pretty", "butterfly butterfly insect pretty buom con trung d"),
    em!("🆑", "button", 7, "cl nút cl cl nut cl", "button cl", "button button cl cl nut cl cl nut cl"),
    em!("🍊", "c", 5, "hoa quả quả cam quýt hoa qua qua cam quyt", "c citrus fruit", "c c citrus fruit hoa qua qua cam quyt hoa qua qua "),
    em!("🚕", "cab", 7, "lái xe màu vàng taxi xe xe cộ lai xe mau vang taxi", "cab cabbie car", "cab cab cabbie car lai xe mau vang taxi xe xe co l"),
    em!("🗄", "cabinet", 3, "tệp tủ tủ hồ sơ tep tu tu ho so", "cabinet file filing", "cabinet cabinet file filing tep tu tu ho so tep tu"),
    em!("🚠", "cable", 7, "cáp cáp treo trên núi núi toa trần cap cap treo tren nui nui", "cable cableway gondola", "cable cable cableway gondola cap cap treo tren nui"),
    em!("🚂", "caboose", 7, "đầu máy xe lửa động cơ đường sắt hơi nước tàu hỏa dau may xe lua dong co duong sat", "caboose engine locomotive", "caboose caboose engine locomotive dau may xe lua d"),
    em!("🌵", "cactus", 4, "cây xương rồng hạn hán sa mạc thiên nhiên thực vật cay xuong rong han han sa mac", "cactus desert drought", "cactus cactus desert drought cay xuong rong han ha"),
    em!("🍰", "cake", 5, "bánh miếng món tráng miệng ngọt banh mieng mon trang mieng", "cake dessert pastry", "cake cake dessert pastry banh mieng mon trang mien"),
    em!("📅", "calendar", 2, "lịch ngày lich ngay", "calendar date", "calendar calendar date lich ngay lich ngay"),
    em!("🤙", "call", 6, "bàn tay bàn tay gọi cho tôi gọi điện ban tay ban tay goi cho toi goi dien", "call hand hang", "call call hand hang ban tay ban tay goi cho toi go"),
    em!("😌", "calm", 1, "mặt mặt nhẹ nhõm nhẹ nhõm mat mat nhe nhom nhe nhom", "calm face peace", "calm calm face peace mat mat nhe nhom nhe nhom mat"),
    em!("📹", "camcorder", 2, "máy quay phim máy quay video video may quay phim may quay video video", "camcorder camera tbt", "camcorder camcorder camera tbt may quay phim may q"),
    em!("🐪", "camel", 7, "cái bướu con lạc đà động vật lạc đà sa mạc cai buou con lac da dong vat", "animal camel desert", "camel animal camel desert cai buou con lac da dong"),
    em!("🎦", "camera", 5, "bộ phim máy ảnh máy quay phim ảnh rạp chiếu phim bo phim may anh may quay", "camera cinema film", "camera camera cinema film bo phim may anh may quay"),
    em!("📷", "camera2", 2, "máy ảnh video may anh video", "camera photo selfie", "camera2 camera photo selfie may anh video may anh "),
    em!("📸", "camera_with_flash", 2, "đèn flash máy ảnh máy ảnh có đèn flash video den flash may anh may anh co den flash", "camera flash video", "camera_with_flash camera flash video den flash may"),
    em!("🏕", "camping", 5, "cắm trại cam trai", "camping", "camping camping cam trai cam trai"),
    em!("🥫", "can", 6, "đóng hộp hộp thực phẩm dong hop hop thuc pham", "can canned food", "can can canned food dong hop hop thuc pham dong ho"),
    em!("✖", "cancel", 7, "× dấu hủy nhân x × dau huy", "× cancel multiplication", "cancel × cancel multiplication × dau huy nhan x "),
    em!("♋", "cancer", 1, "con cua cự giải cung hoàng đạo lá số tử vi con cua cu giai cung hoang dao", "cancer crab horoscope", "cancer cancer crab horoscope con cua cu giai cung "),
    em!("🕎", "candelabrum", 3, "cây đèn menorah cây đèn nến giá đỡ nến tôn giáo cay den menorah cay den nen gia do nen", "candelabrum candlestick hanukkah", "candelabrum candelabrum candlestick hanukkah cay d"),
    em!("🕯", "candle", 3, "ánh sáng nến anh sang nen", "candle light", "candle candle light anh sang nen anh sang nen"),
    em!("🍬", "candy", 5, "kẹo món tráng miệng ngọt keo mon trang mieng ngot", "candy cavities dessert", "candy candy cavities dessert keo mon trang mieng n"),
    em!("🍈", "cantaloupe", 5, "dưa hoa quả dua hoa qua", "cantaloupe fruit melon", "cantaloupe cantaloupe fruit melon dua hoa qua dua "),
    em!("👲", "cap", 2, "đàn ông mũ mũ khang hy người đàn ông đội mũ trung quốc dan ong mu mu khang hy", "cap chinese gua", "cap cap chinese gua dan ong mu mu khang hy nguoi d"),
    em!("♑", "capricorn", 1, "con dê cung hoàng đạo lá số tử vi ma kết con de cung hoang dao la so tu vi", "capricorn goat horoscope", "capricorn capricorn goat horoscope con de cung hoa"),
    em!("🫣", "captivated", 7, "mặt hé mắt nhìn trộm nhìn chằm chằm nhìn lén nhìn trộm quyến rũ mat he mat nhin trom nhin cham cham nhin len", "captivated embarrass eye", "captivated captivated embarrass eye mat he mat nhi"),
    em!("🚓", "car", 7, "cảnh sát tuần tra xe cảnh sát xe hơi canh sat tuan tra xe canh sat", "5–0 car cops", "car 5–0 car cops canh sat tuan tra xe canh sat x"),
    em!("🎴", "card", 5, "hoa kiểu nhật bản quân bài hình hoa thiệp trò chơi hoa kieu nhat ban quan bai hinh hoa", "card cards flower", "card card cards flower hoa kieu nhat ban quan bai "),
    em!("📇", "card_index", 2, "chỉ mục chỉ mục thẻ hộp danh thiếp thẻ chi muc chi muc the hop danh thiep", "card index old", "card_index card index old chi muc chi muc the hop "),
    em!("🗂", "card_index_dividers", 3, "chỉ mục dụng cụ chia dụng cụ chia chỉ mục thẻ thẻ chi muc dung cu chia dung cu chia chi muc the", "card dividers index", "card_index_dividers card dividers index chi muc du"),
    em!("💛", "cardiac", 2, "cảm xúc màu vàng trái tim trái tim màu vàng yêu cam xuc mau vang trai tim", "143 cardiac emotion", "cardiac 143 cardiac emotion cam xuc mau vang trai "),
    em!("🎠", "carousel", 5, "đu quay ngựa giải trí ngựa du quay ngua giai tri ngua", "carousel entertainment horse", "carousel carousel entertainment horse du quay ngua"),
    em!("🎏", "carp", 5, "cá chép cờ cá chép cờ dải lễ kỷ niệm ca chep co ca chep co dai", "carp celebration streamer", "carp carp celebration streamer ca chep co ca chep "),
    em!("🪚", "carpenter", 7, "cắt cưa cưa mộc dụng cụ gỗ xẻ thợ mộc cat cua cua moc", "carpenter carpentry cut", "carpenter carpenter carpentry cut cat cua cua moc "),
    em!("🥕", "carrot", 6, "cà rốt thức ăn thực vật ca rot thuc an thuc vat", "carrot food vegetable", "carrot carrot food vegetable ca rot thuc an thuc v"),
    em!("🛒", "cart", 7, "mua hàng xe đẩy xe mua hàng mua hang xe day xe mua hang", "cart shopping trolley", "cart cart shopping trolley mua hang xe day xe mua "),
    em!("🎰", "casino", 5, "cờ bạc khe máy giật xèng trò chơi co bac khe may giat xeng", "casino gamble gambling", "casino casino gamble gambling co bac khe may giat "),
    em!("🥘", "casserole", 6, "chảo chảo thức ăn nông nồi đất nông paella thức ăn chao chao thuc an nong noi dat", "casserole food paella", "casserole casserole food paella chao chao thuc an "),
    em!("🏰", "castle", 5, "kiểu châu âu lâu đài kieu chau au lau dai", "building castle european", "castle building castle european kieu chau au lau d"),
    em!("🐈", "cat", 7, "động vật mèo thú cưng dong vat meo thu cung", "animal animals cat", "cat animal animals cat dong vat meo thu cung dong "),
    em!("🐱", "cat_face", 7, "động vật mặt mèo thú cưng dong vat mat meo", "animal cat face", "cat_face animal cat face dong vat mat meo thu cung"),
    em!("😹", "cat_with_tears_of_joy", 1, "mặt mặt mèo có nước mắt vui sướng mèo niềm vui nước mắt mat mat meo co nuoc mat vui suong meo", "animal cat face", "cat_with_tears_of_joy animal cat face mat mat meo "),
    em!("😼", "cat_with_wry_smile", 1, "châm biếm con mèo khuôn mặt mặt mèo cười gượng mỉa mai nụ cười cham biem con meo khuon mat", "animal cat face", "cat_with_wry_smile animal cat face cham biem con m"),
    em!("🪍", "catch", 7, "bắt bẫy lưới thu thập bat bay luoi", "catch collect mesh", "catch catch collect mesh bat bay luoi thu thap bat"),
    em!("🫌", "caterpillar", 7, "biến đổi côn trùng di cư hoá bướm hy vọng mỏng manh sâu bướm thay đổi bien doi con trung di cu", "caterpillar change fragile", "caterpillar caterpillar change fragile bien doi co"),
    em!("😦", "caught", 1, "mặt mặt cau miệng há miệng mở nhăn mặt mat mat cau mieng ha mieng", "caught face frown", "caught caught face frown mat mat cau mieng ha mien"),
    em!("⚠", "caution", 1, "cảnh báo thận trọng canh bao than trong", "caution warning", "caution caution warning canh bao than trong canh b"),
    em!("🥂", "celebrate", 6, "chạm cốc chúc mừng cốc đồ uống tiếng keng cham coc chuc mung coc", "celebrate clink clinking", "celebrate celebrate clink clinking cham coc chuc m"),
    em!("🎅", "celebration", 5, "cha claus giáng sinh lễ kỷ niệm ông già noel ông già noen santa cha claus giang sinh", "celebration christmas claus", "celebration celebration christmas claus cha claus "),
    em!("📳", "cell", 2, "chế độ chế độ rung di động điện thoại điện thoại di động rung che do che do rung di dong", "cell communication mobile", "cell cell communication mobile che do che do rung "),
    em!("🪦", "cemetery", 7, "an nghỉ bia mộ mộ nghĩa địa nghĩa trang an nghi bia mo mo", "cemetery dead grave", "cemetery cemetery dead grave an nghi bia mo mo ngh"),
    em!("🤬", "censor", 6, "chửi rủa chửi thề mặt có các ký hiệu trên miệng tức giận chui rua chui the mat co cac ky hieu tren mieng", "censor cursing cussing", "censor censor cursing cussing chui rua chui the ma"),
    em!("🪇", "cha", 7, "âm nhạc lắc lục lạc maraca nhạc cụ nhảy tiệc tùng trống am nhac lac luc lac", "cha dance instrument", "cha cha dance instrument am nhac lac luc lac marac"),
    em!("⛓", "chain", 1, "dây xích xích day xich xich", "chain chains", "chain chain chains day xich xich day xich xich"),
    em!("💺", "chair", 2, "chỗ ngồi ghế cho ngoi ghe", "chair seat", "chair chair seat cho ngoi ghe cho ngoi ghe"),
    em!("🪑", "chair2", 7, "chỗ ngồi ghế ngồi cho ngoi ghe ngoi", "chair seat sit", "chair2 chair seat sit cho ngoi ghe ngoi cho ngoi g"),
    em!("🏆", "champion", 5, "chiến thắng cúp giải thưởng thể thao vô địch chien thang cup giai thuong", "champion champs prize", "champion champion champs prize chien thang cup gia"),
    em!("🪸", "change", 7, "đại dương rặng san hô dai duong rang san ho", "change climate coral", "change change climate coral dai duong rang san ho "),
    em!("💒", "chapel", 2, "đám cưới lãng mạn nhà thờ nhỏ dam cuoi lang man nha tho nho", "chapel hitched nuptials", "chapel chapel hitched nuptials dam cuoi lang man n"),
    em!("📉", "chart", 2, "biểu đồ biểu đồ giảm đồ thị xu hướng xuống bieu do bieu do giam do thi", "chart data decreasing", "chart chart data decreasing bieu do bieu do giam d"),
    em!("📈", "chart_increasing", 2, "biểu đồ biểu đồ tăng đồ thị tăng lên tăng trưởng xu hướng bieu do bieu do tang do thi", "chart data graph", "chart_increasing chart data graph bieu do bieu do "),
    em!("💹", "chart_increasing_with_yen", 2, "biểu đồ biểu đồ đồng yên tăng tăng tiền yên bieu do bieu do dong yen tang tang", "bank chart currency", "chart_increasing_with_yen bank chart currency bieu"),
    em!("✅", "check", 7, "✓ chọn dấu dấu chọn đậm màu trắng dấu tích nút ✓ chon dau done yes", "✓ button check", "check ✓ button check ✓ chon dau dau chon dam m"),
    em!("☑", "check_box_with_check", 1, "✓ chọn dấu tích hoàn thành hộp hộp kiểm có dấu chọn ✓ chon dau tich", "✓ ballot box", "check_box_with_check ✓ ballot box ✓ chon dau t"),
    em!("✔", "check_mark", 7, "✓ chọn dấu dấu kiểm dấu tích ✓ chon dau", "✓ check checked", "check_mark ✓ check checked ✓ chon dau dau kiem"),
    em!("🏁", "checkered", 5, "ca rô chiến thắng cờ ô vuông cuộc đua thể thao ca ro chien thang co o vuong", "checkered chequered finish", "checkered checkered chequered finish ca ro chien t"),
    em!("😀", "cheerful", 1, "cười toe toét mặt mặt cười toe toét cuoi toe toet mat mat cuoi toe toet", "cheerful cheery face", "cheerful cheerful cheery face cuoi toe toet mat ma"),
    em!("📣", "cheering", 2, "cổ vũ loa phóng thanh co vu loa phong thanh", "cheering megaphone sound", "cheering cheering megaphone sound co vu loa phong "),
    em!("🫕", "cheese", 7, "lẩu phô mai nấu chảy nồi phô mai sô cô la thức ăn trượt tuyết lau pho mai nau chay noi", "cheese chocolate fondue", "cheese cheese chocolate fondue lau pho mai nau cha"),
    em!("🧀", "cheese_wedge", 6, "miếng pho mát phô mai mieng pho mat pho mai", "cheese wedge", "cheese_wedge cheese wedge mieng pho mat pho mai mi"),
    em!("🔪", "chef", 3, "dao dao làm bếp dụng cụ hocho nấu nướng vũ khí dao dao lam bep dung cu", "chef cooking hocho", "chef chef cooking hocho dao dao lam bep dung cu ho"),
    em!("🧪", "chemist", 6, "hóa học khoa học nhà hóa học ống nghiệm phòng thí nghiệm thí nghiệm hoa hoc khoa hoc nha hoa hoc", "chemist chemistry experiment", "chemist chemist chemistry experiment hoa hoc khoa "),
    em!("🍒", "cherries", 5, "anh đào hoa quả màu đỏ quả mọng thực vật trái cây anh dao hoa qua mau do", "berries cherries cherry", "cherries berries cherries cherry anh dao hoa qua m"),
    em!("🌸", "cherry_blossom", 4, "hoa hoa anh đào thực vật hoa hoa anh dao thuc vat", "blossom cherry flower", "cherry_blossom blossom cherry flower hoa hoa anh d"),
    em!("♟", "chess", 1, "bịp cờ quân tốt thí tốt tốt bip co quan tot", "chess dupe expendable", "chess chess dupe expendable bip co quan tot thi to"),
    em!("🐔", "chicken", 7, "chim động vật gà chim dong vat ga", "animal bird chicken", "chicken animal bird chicken chim dong vat ga chim "),
    em!("🧆", "chickpea", 6, "đậu hồi falafel thịt viên dau hoi falafel thit vien", "chickpea falafel meatball", "chickpea chickpea falafel meatball dau hoi falafel"),
    em!("🧒", "child", 6, "giới tính chung giới tính không xác định trẻ trẻ em gioi tinh chung gioi tinh khong xac dinh tre", "bright-eyed child grandchild", "child bright-eyed child grandchild gioi tinh chung"),
    em!("🚸", "children_crossing", 7, "cho người đi bộ đi qua giao thông qua đường cho trẻ em trẻ em cho nguoi di bo di qua giao thong", "child children crossing", "children_crossing child children crossing cho nguo"),
    em!("🍪", "chip", 5, "bánh quy món tráng miệng ngọt banh quy mon trang mieng ngot", "chip chocolate cookie", "chip chip chocolate cookie banh quy mon trang mien"),
    em!("🐿", "chipmunk", 7, "con sóc sóc chuột con soc soc chuot", "animal chipmunk squirrel", "chipmunk animal chipmunk squirrel con soc soc chuo"),
    em!("🍫", "chocolate_bar", 5, "món tráng miệng ngọt sô cô la thanh thanh sô cô la mon trang mieng ngot so co la", "bar candy chocolate", "chocolate_bar bar candy chocolate mon trang mieng "),
    em!("🥩", "chop", 6, "bít tết sườn sườn cừu sườn lợn tảng thịt bit tet suon suon cuu", "chop cut lambchop", "chop chop cut lambchop bit tet suon suon cuu suon "),
    em!("🥢", "chopsticks", 6, "đũa dua", "chopsticks hashi jeotgarak", "chopsticks chopsticks hashi jeotgarak dua dua"),
    em!("✝", "christ", 7, "chữ thập cơ đốc thánh giá la-tinh tôn giáo chu thap co doc thanh gia la-tinh", "christ christian cross", "christ christ christian cross chu thap co doc than"),
    em!("☦", "christian", 1, "cơ đốc thập giá thập giá chính thống giáo tôn giáo co doc thap gia thap gia chinh thong giao", "christian cross orthodox", "christian christian cross orthodox co doc thap gia"),
    em!("🌲", "christmas", 4, "cây cây thông cây thường xanh giáng sinh rừng cay cay thong cay thuong xanh", "christmas evergreen forest", "christmas christmas evergreen forest cay cay thong"),
    em!("🎄", "christmas_tree", 5, "cây cây thông noel giáng sinh lễ kỷ niệm cay cay thong noel giang sinh", "celebration christmas tree", "christmas_tree celebration christmas tree cay cay "),
    em!("◉", "cicles", 7, "dấu chấm trong vòng tròn hình tròn đồng tâm đặc hình tròn rỗng chứa hình tròn đặc mắt cá quận dau cham trong vong tron hinh tron dong tam dac hinh tron rong chua hinh tron dac", "cicles circle circled", "cicles cicles circle circled dau cham trong vong t"),
    em!("🚬", "cigarette", 7, "hút thuốc thuốc lá hut thuoc thuoc la", "cigarette smoking", "cigarette cigarette smoking hut thuoc thuoc la hut"),
    em!("🎞", "cinema", 5, "khung khung hình phim phim rạp chiếu phim khung khung hinh phim phim", "cinema film frames", "cinema cinema film frames khung khung hinh phim ph"),
    em!("◎", "circle", 7, "đích hình tròn đồng tâm hình tròn kép dich hinh tron dong tam hinh tron kep", "circle circles concentric", "circle circle circles concentric dich hinh tron do"),
    em!("◐", "circle_left_half_filled", 7, "hình tròn nửa trái đặc hinh tron nua trai dac", "circle filled half", "circle_left_half_filled circle filled half hinh tr"),
    em!("◒", "circle_lower_half_filled", 7, "hình tròn nửa dưới đặc hinh tron nua duoi dac", "circle filled half", "circle_lower_half_filled circle filled half hinh t"),
    em!("◑", "circle_right_half_filled", 7, "hình tròn nửa phải đặc hinh tron nua phai dac", "circle filled half", "circle_right_half_filled circle filled half hinh t"),
    em!("◓", "circle_upper_half_filled", 7, "hình tròn nửa trên đặc hinh tron nua tren dac", "circle filled half", "circle_upper_half_filled circle filled half hinh t"),
    em!("◔", "circle_upper_right_quadrant", 7, "hình tròn góc phần tư phía trên bên phải đặc hinh tron goc phan tu phia tren ben phai dac", "circle filled quadrant", "circle_upper_right_quadrant circle filled quadrant"),
    em!("◍", "circle_with_vertical_fill", 7, "hình tròn có sọc dọc hinh tron co soc doc", "circle fill vertical", "circle_with_vertical_fill circle fill vertical hin"),
    em!("🎪", "circus", 5, "lều lều rạp xiếc rạp xiếc leu leu rap xiec rap xiec", "circus tent", "circus circus tent leu leu rap xiec rap xiec leu l"),
    em!("🍋", "citrus", 5, "chanh chanh tây chua họ cam quýt hoa quả chanh chanh tay chua", "citrus fruit lemon", "citrus citrus fruit lemon chanh chanh tay chua ho "),
    em!("🏙", "city", 5, "khung cảnh thành phố thành phố khung canh thanh pho thanh pho", "city cityscape", "city city cityscape khung canh thanh pho thanh pho"),
    em!("🌆", "cityscape_at_dusk", 4, "buổi tối hoàng hôn khung cảnh thành phố lúc chạng vạng mặt trời lặn phong cảnh thành phố buoi toi hoang hon khung canh thanh pho luc chang vang", "at building city", "cityscape_at_dusk at building city buoi toi hoang "),
    em!("🪭", "clack", 7, "e thẹn làm mát múa nóng quạt quạt giấy tán tỉnh vỗ cánh e then lam mat mua", "clack clap cool", "clack clack clap cool e then lam mat mua nong quat"),
    em!("🗜", "clamp", 3, "cái kẹp cặp dụng cụ nén cai kep cap dung cu", "clamp compress tool", "clamp clamp compress tool cai kep cap dung cu nen "),
    em!("👏", "clap", 2, "hai bàn tay đang vỗ tay vỗ tay hai ban tay dang vo tay vo tay votay", "applause approval awesome", "clap applause approval awesome hai ban tay dang vo"),
    em!("🏛", "classical_building", 5, "cổ điển tòa nhà cổ điển co dien toa nha co dien", "building classical", "classical_building building classical co dien toa "),
    em!("🧐", "classy", 6, "giàu có mặt với kính một mắt ngột ngạt thượng lưu giau co mat voi kinh mot mat ngot ngat", "classy face fancy", "classy classy face fancy giau co mat voi kinh mot "),
    em!("✊", "clenched", 7, "cú đấm đoàn kết nắm đấm giơ lên nắm tay siết chặt tay cu dam doan ket nam dam gio len", "clenched fist hand", "clenched clenched fist hand cu dam doan ket nam da"),
    em!("🧗", "climb", 6, "leo núi leo trèo người đang leo núi người leo trèo người phụ nữ leo núi nhà leo núi núi leo nui leo treo nguoi dang leo nui", "climb climber climbing", "climb climb climber climbing leo nui leo treo nguo"),
    em!("📋", "clipboard", 2, "bảng ghi nhớ ghi chú việc cần làm bang ghi nho ghi chu viec can lam", "clipboard do list", "clipboard clipboard do list bang ghi nho ghi chu v"),
    em!("🕙", "clock", 3, "00 10 10:00 đồng hồ giờ mười 00 10 10:00", "0 10 10:00", "clock 0 10 10:00 00 10 10:00 dong ho gio muoi 00 1"),
    em!("🔃", "clockwise_vertical_arrows", 3, "chiều kim đồng hồ mũi tên mũi tên thẳng đứng theo chiều kim đồng hồ tải lại chieu kim dong ho mui ten mui ten thang dung theo chieu kim dong ho", "arrow arrows clockwise", "clockwise_vertical_arrows arrow arrows clockwise c"),
    em!("😓", "close", 1, "lạnh mặt mặt chán nản với mồ hôi mồ hôi lanh mat mat chan nan voi mo hoi", "close cold downcast", "close close cold downcast lanh mat mat chan nan vo"),
    em!("😙", "closed", 1, "cười hôn mắt mặt cuoi hon mat", "143 closed date", "closed 143 closed date cuoi hon mat mat cuoi hon m"),
    em!("📕", "closed_book", 2, "đóng giáo dục sách dong giao duc sach", "book closed education", "closed_book book closed education dong giao duc sa"),
    em!("📪", "closed_mailbox_with_lowered", 2, "đóng hòm thư hộp thư hộp thư được đóng với lá cờ nằm ngang nằm ngang thư dong hom thu hop thu", "closed flag lowered", "closed_mailbox_with_lowered closed flag lowered do"),
    em!("📫", "closed_mailbox_with_raised_flag", 2, "đóng hòm thư hộp thư hộp thư được đóng với lá cờ đứng thư dong hom thu hop thu", "closed communication flag", "closed_mailbox_with_raised_flag closed communicati"),
    em!("🌂", "closed_umbrella", 4, "chiếc ô mưa ô đã đóng quần áo chiec o mua o da dong", "closed clothing rain", "closed_umbrella closed clothing rain chiec o mua o"),
    em!("👛", "clothes", 2, "đồng tiền quần áo tiền xu ví dong tien quan ao tien xu", "clothes clothing coin", "clothes clothes clothing coin dong tien quan ao ti"),
    em!("👘", "clothing", 2, "kimono quần áo kimono quan ao", "clothing comfortable kimono", "clothing clothing comfortable kimono kimono quan a"),
    em!("🌨", "cloud", 4, "đám mây với tuyết lạnh mây tuyết dam may voi tuyet lanh may", "cloud cold snow", "cloud cloud cold snow dam may voi tuyet lanh may t"),
    em!("☁", "cloud2", 1, "âm u đám mây mây thời tiết am u dam may may", "cloud weather", "cloud2 cloud weather am u dam may may thoi tiet am"),
    em!("🌩", "cloud_with_lightning", 4, "đám mây với tia chớp mây sét thời tiết dam may voi tia chop may set", "cloud lightning weather", "cloud_with_lightning cloud lightning weather dam m"),
    em!("⛈", "cloud_with_lightning_and_rain", 1, "đám mây kèm chớp và mưa đám mây với tia chớp và mưa mây mưa sấm dam may kem chop va mua dam may voi tia chop va mua may", "cloud lightning rain", "cloud_with_lightning_and_rain cloud lightning rain"),
    em!("🌧", "cloud_with_rain", 4, "mây mây và mưa mưa may may va mua mua", "cloud rain weather", "cloud_with_rain cloud rain weather may may va mua "),
    em!("🍀", "clover", 5, "4 bốn cỏ bốn lá lá cây thực vật 4 bon co bon la", "4 clover four", "clover 4 clover four 4 bon co bon la la cay thuc v"),
    em!("🤡", "clown", 6, "hề mặt he mat", "clown face", "clown clown face he mat he mat"),
    em!("♣", "club_suit", 1, "bài bộ bài nhép bộ nhép trò chơi bai bo bai nhep bo nhep", "card club clubs", "club_suit card club clubs bai bo bai nhep bo nhep "),
    em!("🫆", "clue", 7, "danh tính dấu vân tay pháp y sự an toàn danh tinh dau van tay phap y", "clue crime detective", "clue clue crime detective danh tinh dau van tay ph"),
    em!("👝", "clutch_bag", 2, "quần áo túi túi cắp nách túi nhỏ quan ao tui tui cap nach", "bag clothes clothing", "clutch_bag bag clothes clothing quan ao tui tui ca"),
    em!("🪳", "cockroach", 7, "con gián côn trùng động vật con gian con trung dong vat", "animal cockroach insect", "cockroach animal cockroach insect con gian con tru"),
    em!("🍸", "cocktail_glass", 5, "cocktail đồ uống ly quán bar cocktail do uong ly", "alcohol bar booze", "cocktail_glass alcohol bar booze cocktail do uong "),
    em!("🥥", "coconut", 6, "cây dừa dừa pina colada cay dua dua pina colada", "coconut colada palm", "coconut coconut colada palm cay dua dua pina colad"),
    em!("☕", "coffee", 1, "buổi sáng cà phê caffeine chai đồ uống nóng nóng hổi trà buoi sang ca phe caffeine cafe caphe", "beverage cafe caffeine", "coffee beverage cafe caffeine buoi sang ca phe caf"),
    em!("⚰", "coffin", 1, "cái chết quan tài cai chet quan tai", "coffin dead death", "coffin coffin dead death cai chet quan tai cai che"),
    em!("⚙", "cog", 1, "bánh răng dụng cụ banh rang dung cu", "cog cogwheel gear", "cog cog cogwheel gear banh rang dung cu banh rang "),
    em!("🪙", "coin", 7, "bạc đô la đồng tiền euro giàu kho báu kim loại tiền vàng bac do la dong tien", "coin dollar euro", "coin coin dollar euro bac do la dong tien euro gia"),
    em!("🍍", "colada", 5, "dứa hoa quả nhiệt đới dua hoa qua nhiet doi", "colada fruit pina", "colada colada fruit pina dua hoa qua nhiet doi dua"),
    em!("💧", "cold", 2, "giọt nước hài hước lạnh mồ hôi rơi giot nuoc hai huoc lanh", "cold comic drop", "cold cold comic drop giot nuoc hai huoc lanh mo ho"),
    em!("🥶", "cold_face", 6, "đóng băng lạnh lạnh cứng mặt lạnh mặt xanh tê cóng dong bang lanh lanh cung", "blue blue-faced cold", "cold_face blue blue-faced cold dong bang lanh lanh"),
    em!("📌", "collage", 2, "cái ghim đinh ghim cai ghim dinh ghim", "collage pin pushpin", "collage collage pin pushpin cai ghim dinh ghim cai"),
    em!("🤼", "combat", 6, "đấu vật đô vật giải đấu vật người chơi vật trên võ đài vật dau vat do vat giai dau vat", "combat duel grapple", "combat combat duel grapple dau vat do vat giai dau"),
    em!("☄", "comet", 1, "sao chổi vũ trụ sao choi vu tru", "comet space", "comet comet space sao choi vu tru sao choi vu tru"),
    em!("🫂", "comfort", 7, "cảm ơn hai người ôm nhau ôm tạm biệt tình bạn tình yêu xin chào cam on hai nguoi om nhau om", "comfort embrace farewell", "comfort comfort embrace farewell cam on hai nguoi "),
    em!("💠", "comic", 2, "bên trong hài hước hình học hình thoi hình thoi có chấm hình thoi có dấu chấm ben trong hai huoc hinh hoc", "comic diamond dot", "comic comic diamond dot ben trong hai huoc hinh ho"),
    em!("📠", "communication", 2, "fax máy fax fax may fax", "communication fax machine", "communication communication fax machine fax may fa"),
    em!("🧭", "compass", 6, "điều hướng định hướng la bàn từ tính dieu huong dinh huong la ban", "compass direction magnetic", "compass compass direction magnetic dieu huong dinh"),
    em!("🖥", "computer", 3, "màn hình máy tính máy tính để bàn man hinh may tinh may tinh de ban", "computer desktop monitor", "computer computer desktop monitor man hinh may tin"),
    em!("💽", "computer_disk", 2, "đĩa đĩa máy tính đĩa mini máy tính quang học dia dia may tinh dia mini", "computer disk minidisk", "computer_disk computer disk minidisk dia dia may t"),
    em!("🖱", "computer_mouse", 3, "chuột máy tính máy tính chuot may tinh may tinh", "computer mouse", "computer_mouse computer mouse chuot may tinh may t"),
    em!("😣", "concentrate", 1, "đau đầu kiên nhẫn mặt mặt kiên nhẫn tập trung dau dau kien nhan mat", "concentrate concentration face", "concentrate concentrate concentration face dau dau"),
    em!("🫙", "condiment", 7, "bình đựng cửa hàng gia vị nước sốt thùng chứa trống rỗng binh dung cua hang gia vi", "condiment container empty", "condiment condiment container empty binh dung cua "),
    em!("🎊", "confetti_ball", 5, "bóng hoa giấy bữa tiệc lễ kỷ niệm quả bóng bong hoa giay bua tiec le ky niem", "ball celebrate celebration", "confetti_ball ball celebrate celebration bong hoa "),
    em!("🫤", "confused", 7, "buồn chán hoài nghi không chắc chắn mặt có miệng xiên thất vọng buon chan hoai nghi khong chac chan", "confused confusion diagonal", "confused confused confusion diagonal buon chan hoa"),
    em!("🚩", "construction", 7, "cờ cờ tam giác đánh dấu xây dựng co co tam giac danh dau", "construction flag golf", "construction construction flag golf co co tam giac"),
    em!("🔭", "contact", 3, "dụng cụ khoa học kính viễn vọng dung cu khoa hoc kinh vien vong", "contact extraterrestrial science", "contact contact extraterrestrial science dung cu k"),
    em!("◈", "containing", 7, "hình kim cương rỗng chứa hình kim cương đặc hinh kim cuong rong chua hinh kim cuong dac", "containing diamond filled", "containing containing diamond filled hinh kim cuon"),
    em!("🎛", "control", 5, "điều khiển nhạc núm núm điều khiển dieu khien nhac num", "control knobs music", "control control knobs music dieu khien nhac num nu"),
    em!("🎮", "controller", 5, "giải trí tay điều khiển thiết bị điều khiển trò chơi trò chơi điện tử giai tri tay dieu khien thiet bi dieu khien", "controller entertainment game", "controller controller entertainment game giai tri "),
    em!("🥨", "convoluted", 6, "bánh quy xoắn xoắn banh quy xoan xoan", "convoluted pretzel twisted", "convoluted convoluted pretzel twisted banh quy xoa"),
    em!("🍚", "cooked", 5, "cơm gạo nấu chín com gao nau chin", "cooked food rice", "cooked cooked food rice com gao nau chin com gao n"),
    em!("🥠", "cookie", 6, "bánh quy may mắn tiên tri banh quy may man tien tri", "cookie fortune prophecy", "cookie cookie fortune prophecy banh quy may man ti"),
    em!("🍳", "cooking", 5, "cái chảo chiên nấu ăn trứng cai chao chien nau an", "breakfast cooking easy", "cooking breakfast cooking easy cai chao chien nau "),
    em!("🆒", "cool_button", 7, "cool mát nút cool cool mat nut cool", "button cool", "cool_button button cool cool mat nut cool cool mat"),
    em!("🚁", "copter", 7, "máy bay trực thăng xe cộ may bay truc thang xe co", "copter helicopter roflcopter", "copter copter helicopter roflcopter may bay truc t"),
    em!("🪢", "cord", 7, "bện buộc dây thừng nút thắt rối xoắn ben buoc day thung", "cord knot rope", "cord cord knot rope ben buoc day thung nut that ro"),
    em!("🌽", "corn", 4, "bắp ngô bap ngo", "corn crops ear", "corn corn crops ear bap ngo bap ngo"),
    em!("🪌", "correction", 7, "chà xát hoàn tác loại bỏ lỗi sai sót sửa đổi tẩy vẽ viết xoá cha xat hoan tac loai bo", "correction delete drawing", "correction correction delete drawing cha xat hoan "),
    em!("💄", "cosmetics", 2, "mỹ phẩm son môi trang điểm my pham son moi trang diem", "cosmetics date lipstick", "cosmetics cosmetics date lipstick my pham son moi "),
    em!("😫", "cost", 1, "mặt mặt mệt mỏi mệt mỏi mat mat met moi met moi", "cost face feels", "cost cost face feels mat mat met moi met moi mat m"),
    em!("🛋", "couch", 7, "đèn đi văng ghế dài và đèn khách sạn den di vang ghe dai va den", "couch hotel lamp", "couch couch hotel lamp den di vang ghe dai va den "),
    em!("💑", "couple_with_heart", 2, "cặp đôi cặp đôi với trái tim yêu cap doi cap doi voi trai tim yeu", "anniversary babe bae", "couple_with_heart anniversary babe bae cap doi cap"),
    em!("🐄", "cow", 7, "bò cái bò sữa động vật sữa trang trại bo cai bo sua dong vat", "animal animals cow", "cow animal animals cow bo cai bo sua dong vat sua "),
    em!("🐮", "cow_face", 7, "bò bò cái động vật mặt sữa trang trại bo bo cai dong vat", "animal cow face", "cow_face animal cow face bo bo cai dong vat mat su"),
    em!("🤠", "cowboy", 6, "cao bồi mặt mặt đội mũ cao bồi mũ nữ cao bồi cao boi mat mat doi mu cao boi", "cowboy cowgirl face", "cowboy cowboy cowgirl face cao boi mat mat doi mu "),
    em!("🦀", "crab", 6, "cua cung cự giải cung hoàng đạo cua cung cu giai cung hoang dao", "cancer crab zodiac", "crab cancer crab zodiac cua cung cu giai cung hoan"),
    em!("🔓", "cracked", 3, "khóa mở khoa mo", "cracked lock open", "cracked cracked lock open khoa mo khoa mo"),
    em!("🍘", "cracker", 5, "bánh quy giòn gạo thực phẩm banh quy gion gao thuc pham", "cracker food rice", "cracker cracker food rice banh quy gion gao thuc p"),
    em!("🖍", "crayon", 3, "bút sáp màu but sap mau", "crayon", "crayon crayon but sap mau but sap mau"),
    em!("🫨", "crazy", 7, "choáng động đất hốt hoảng lắc mặt ngạc nhiên rung sốc sửng sốt wow choang dong dat hot hoang", "crazy daze earthquake", "crazy crazy daze earthquake choang dong dat hot ho"),
    em!("🍦", "cream", 5, "cái kem kem mềm món tráng miệng ngọt cai kem kem mem", "cream dessert food", "cream cream dessert food cai kem kem mem mon trang"),
    em!("👹", "creature", 2, "mặt mặt quỷ quái vật quỷ ăn thịt người sinh vật truyện cổ tích tưởng tượng mat mat quy quai vat", "creature devil face", "creature creature devil face mat mat quy quai vat "),
    em!("💳", "credit_card", 2, "ngân hàng thanh toán thẻ thẻ tín dụng tiền tín dụng ngan hang thanh toan the", "bank card cash", "credit_card bank card cash ngan hang thanh toan th"),
    em!("🌒", "crescent", 4, "lưỡi liềm mặt trăng trăng lưỡi liềm đầu tháng tròn dần luoi liem mat trang trang luoi liem dau thang", "crescent dreams moon", "crescent crescent dreams moon luoi liem mat trang "),
    em!("🌙", "crescent_moon", 4, "lưỡi liềm mặt trăng trăng lưỡi liềm luoi liem mat trang trang luoi liem", "crescent moon ramadan", "crescent_moon crescent moon ramadan luoi liem mat "),
    em!("🦗", "cricket", 6, "bọ bộ cánh thẳng châu chấu côn trùng dế động vật bo bo canh thang chau chau", "animal bug cricket", "cricket animal bug cricket bo bo canh thang chau c"),
    em!("🏏", "cricket_game", 5, "gậy đánh bóng quả bóng trò chơi trò chơi cricket gay danh bong qua bong tro choi", "ball bat cricket", "cricket_game ball bat cricket gay danh bong qua bo"),
    em!("🐊", "crocodile", 7, "cá sấu động vật sở thú ca sau dong vat so thu", "animal crocodile zoo", "crocodile animal crocodile zoo ca sau dong vat so "),
    em!("🤞", "cross", 6, "bàn tay chéo hai ngón tay bắt chéo may mắn ngón tay ban tay cheo hai ngon tay bat cheo", "cross crossed finger", "cross cross crossed finger ban tay cheo hai ngon t"),
    em!("❎", "cross_mark_button", 7, "dấu dấu nhân hình vuông nút dấu gạch chéo dau dau nhan hinh vuong", "× button cross", "cross_mark_button × button cross dau dau nhan hin"),
    em!("⚔", "crossed", 1, "bắt chéo kiếm kiếm bắt chéo vũ khí bat cheo kiem kiem bat cheo", "crossed swords weapon", "crossed crossed swords weapon bat cheo kiem kiem b"),
    em!("🎌", "crossed_flags", 5, "bắt chéo cờ bắt chéo gạch chéo kiểu nhật bản lễ kỷ niệm bat cheo co bat cheo gach cheo", "celebration cross crossed", "crossed_flags celebration cross crossed bat cheo c"),
    em!("😵", "crossedout", 1, "chóng mặt mặt mặt chóng mặt mệt ốm chong mat mat mat chong mat", "crossed-out dead dizzy", "crossedout crossed-out dead dizzy chong mat mat ma"),
    em!("👑", "crown", 2, "gia đình hoàng gia nữ hoàng quần áo vua vương miện gia dinh hoang gia nu hoang quan ao", "clothing crown family", "crown clothing crown family gia dinh hoang gia nu "),
    em!("😢", "cry", 1, "buồn khóc mặt nước mắt buon khoc mat", "awful cry crying", "cry awful cry crying buon khoc mat nuoc mat buon k"),
    em!("😩", "crying", 1, "kiệt sức mặt mặt kiệt sức mệt mỏi kiet suc mat mat kiet suc", "crying face fail", "crying crying face fail kiet suc mat mat kiet suc "),
    em!("😿", "crying_cat", 1, "buồn khóc mặt mặt mèo đang khóc mèo nước mắt buon khoc mat", "animal cat cry", "crying_cat animal cat cry buon khoc mat mat meo da"),
    em!("🔮", "crystal_ball", 3, "dụng cụ giả tưởng pha lê quả bóng quả cầu pha lê truyện cổ tích vận may dung cu gia tuong pha le", "ball crystal fairy", "crystal_ball ball crystal fairy dung cu gia tuong "),
    em!("🥒", "cucumber", 6, "dưa chua dưa chuột thức ăn thực vật dua chua dua chuot thuc an", "cucumber food pickle", "cucumber cucumber food pickle dua chua dua chuot t"),
    em!("🥤", "cup", 6, "cốc mạch nha nước nước ép ống hút soda uống coc mach nha nuoc", "cup drink juice", "cup cup drink juice coc mach nha nuoc nuoc ep ong "),
    em!("🪉", "cupid", 7, "âm nhạc dàn nhạc nhạc cụ thần tình yêu tình yêu am nhac dan nhac nhac cu", "cupid harp instrument", "cupid cupid harp instrument am nhac dan nhac nhac "),
    em!("🤲", "cupped", 6, "cầu nguyện hai bàn tay chạm vào nhau lời cầu nguyện cau nguyen hai ban tay cham vao nhau loi cau nguyen", "cupped dua hands", "cupped cupped dua hands cau nguyen hai ban tay cha"),
    em!("➿", "curl", 7, "cong kép vòng lặp vòng lặp đôi vòng lặp kép cong kep vong lap", "curl curly double", "curl curl curly double cong kep vong lap vong lap "),
    em!("🥌", "curling", 6, "bi đá trên băng đá trò chơi bi da tren bang da tro choi", "curling game rock", "curling curling game rock bi da tren bang da tro c"),
    em!("🦱", "curly_hair", 6, "quăn tóc xoăn xoăn xù quan toc xoan xoan", "afro curly hair", "curly_hair afro curly hair quan toc xoan xoan xu q"),
    em!("➰", "curly_loop", 7, "cong vòng lặp cong vong lap", "curl curly loop", "curly_loop curl curly loop cong vong lap cong vong"),
    em!("💱", "currency_exchange", 2, "đổi tiền ngân hàng tiền tiền tệ doi tien ngan hang tien", "bank currency exchange", "currency_exchange bank currency exchange doi tien "),
    em!("🍛", "curry", 5, "cà ri cơm cơm cà ri ca ri com com ca ri", "curry food rice", "curry curry food rice ca ri com com ca ri ca ri co"),
    em!("🍮", "custard", 5, "bánh bánh trứng món tráng miệng ngọt banh banh trung mon trang mieng", "custard dessert pudding", "custard custard dessert pudding banh banh trung mo"),
    em!("🛃", "customs", 7, "hải quan hai quan", "customs packing", "customs customs packing hai quan hai quan"),
    em!("✂", "cut", 7, "cắt dụng cụ kéo cat dung cu keo", "cut cutting paper", "cut cut cutting paper cat dung cu keo cat dung cu "),
    em!("🌀", "cyclone", 4, "bão choáng váng hình lốc xoáy xoáy bao choang vang hinh loc xoay", "cyclone dizzy hurricane", "cyclone cyclone dizzy hurricane bao choang vang hi"),
    em!("🗡", "dagger", 3, "dao dao găm nguy hiểm vũ khí dao dao gam nguy hiem", "dagger knife weapon", "dagger dagger knife weapon dao dao gam nguy hiem v"),
    em!("🕺", "dance", 3, "khiêu vũ người đàn ông người đàn ông đang khiêu vũ khieu vu nguoi dan ong nguoi dan ong dang khieu vu", "dance dancer dancing", "dance dance dancer dancing khieu vu nguoi dan ong "),
    em!("⚡", "danger", 1, "cú đánh điện điện cao thế nguy hiểm sét tự nhiên cu danh dien dien cao the", "danger electric electricity", "danger danger electric electricity cu danh dien di"),
    em!("🍡", "dango", 5, "bánh trôi nhật bản món kiểu nhật bản món tráng miệng ngọt que banh troi nhat ban mon kieu nhat ban mon trang mieng", "dango dessert japanese", "dango dango dessert japanese banh troi nhat ban mo"),
    em!("🏿", "dark", 5, "loại 6 màu da màu da tối loai 6 mau da mau da toi", "6 dark skin", "dark 6 dark skin loai 6 mau da mau da toi loai 6 m"),
    em!("🕶", "dark2", 3, "bóng tối đeo kính kính mắt kính râm mắt bong toi deo kinh kinh mat", "dark eye eyewear", "dark2 dark eye eyewear bong toi deo kinh kinh mat "),
    em!("〰", "dash", 7, "dấu dấu gạch ngang dấu gạch ngang lượn sóng lượn sóng dau dau gach ngang dau gach ngang luon song", "dash punctuation wavy", "dash dash punctuation wavy dau dau gach ngang dau "),
    em!("😗", "date", 1, "hôn mặt hon mat", "143 date dating", "date 143 date dating hon mat hon mat"),
    em!("💋", "dating", 2, "dấu nụ hôn hôn môi dau nu hon hon moi", "dating emotion heart", "dating dating emotion heart dau nu hon hon moi dau"),
    em!("✡", "david", 7, "david do thái ngôi sao ngôi sao sáu cánh người do thái tôn giáo david do thai ngoi sao", "david jew jewish", "david david jew jewish david do thai ngoi sao ngoi"),
    em!("🧖", "day", 6, "mát xa người ở trong phòng xông hơi người phụ nữ trong phòng xông hơi nhà tắm hơi phòng xông hơi sang chảnh spa thư giãn mat xa nguoi o trong phong xong hoi nguoi phu nu trong phong xong hoi", "day luxurious pamper", "day day luxurious pamper mat xa nguoi o trong phon"),
    em!("🧏", "deaf_person", 6, "điếc hỗ trợ tiếp cận khiếm thính nghe người khiếm thính tai diec ho tro tiep can khiem thinh", "accessibility deaf ear", "deaf_person accessibility deaf ear diec ho tro tie"),
    em!("🌳", "deciduous", 4, "cây cây rụng lá rơi rụng lá cay cay rung la roi", "deciduous forest green", "deciduous deciduous forest green cay cay rung la r"),
    em!("🪴", "decor", 7, "chậu cây mọc nhà nuôi dưỡng thực vật trang trí trồng trong chậu chau cay moc nha", "decor grow house", "decor decor grow house chau cay moc nha nuoi duong"),
    em!("💟", "decoration", 2, "hình trang trí trái tim trái tim hinh trang tri trai tim trai tim", "143 decoration emotion", "decoration 143 decoration emotion hinh trang tri t"),
    em!("🦌", "deer", 6, "động vật hươu dong vat huou", "animal deer", "deer animal deer dong vat huou dong vat huou"),
    em!("🪯", "deg", 7, "biểu tượng khanda deg tegh fateh đức tin khalsa sikh sikh giáo tôn giáo bieu tuong khanda deg tegh fateh duc tin", "deg fateh khalsa", "deg deg fateh khalsa bieu tuong khanda deg tegh fa"),
    em!("😋", "delicious", 1, "cười mặt mặt thưởng thức món ngon ngon ngon tuyệt thưởng thức cuoi mat mat thuong thuc mon ngon", "delicious eat face", "delicious delicious eat face cuoi mat mat thuong t"),
    em!("📨", "delivering", 2, "email nhận phong bì phong bì thư đến thư thư đến email nhan phong bi", "delivering e-mail email", "delivering delivering e-mail email email nhan phon"),
    em!("🚚", "delivery_truck", 7, "giao hàng xe tải xe tải giao hàng giao hang xe tai xe tai giao hang", "car delivery drive", "delivery_truck car delivery drive giao hang xe tai"),
    em!("😈", "demon", 1, "cười mặt mặt cười có sừng sừng truyện cổ tích tưởng tượng cuoi mat mat cuoi co sung", "demon devil evil", "demon demon devil evil cuoi mat mat cuoi co sung s"),
    em!("🦷", "dentist", 6, "nha sĩ răng trắng trắng ngọc nha si rang trang", "dentist pearly teeth", "dentist dentist pearly teeth nha si rang trang tra"),
    em!("🏬", "department_store", 5, "cửa hàng cửa hàng bách hóa cua hang cua hang bach hoa", "building department store", "department_store building department store cua han"),
    em!("🫥", "depressed", 7, "ẩn biến mất chán nản hướng nội mặt có đường viền chấm chấm thất vọng vô hình an bien mat chan nan", "depressed disappear dotted", "depressed depressed disappear dotted an bien mat c"),
    em!("🏚", "derelict", 5, "bỏ hoang ngôi nhà ngôi nhà bỏ hoang bo hoang ngoi nha ngoi nha bo hoang", "derelict home house", "derelict derelict home house bo hoang ngoi nha ngo"),
    em!("🏜", "desert", 5, "sa mạc sa mac", "desert", "desert desert sa mac sa mac"),
    em!("🏝", "desert_island", 5, "đảo hoang dao hoang", "desert island", "desert_island desert island dao hoang dao hoang"),
    em!("🍧", "dessert", 5, "bào đá bào kem món tráng miệng ngọt bao da bao kem", "dessert ice restaurant", "dessert dessert ice restaurant bao da bao kem mon "),
    em!("🕵", "detective", 3, "gián điệp thám tử trinh thám gian diep tham tu trinh tham", "detective sleuth spy", "detective detective sleuth spy gian diep tham tu t"),
    em!("💍", "diamond", 2, "kim cương nhẫn kim cuong nhan", "diamond engaged engagement", "diamond diamond engaged engagement kim cuong nhan "),
    em!("♦", "diamond_suit", 1, "bài bộ bài rô bộ rô trò chơi bai bo bai ro bo ro", "card diamond game", "diamond_suit card diamond game bai bo bai ro bo ro"),
    em!("🧷", "diaper", 6, "chất thải ghim băng tã chat thai ghim bang ta", "diaper pin punk", "diaper diaper pin punk chat thai ghim bang ta chat"),
    em!("🎲", "dice", 5, "con xúc xắc gieo xúc xắc trò chơi trò xúc xắc xúc xắc con xuc xac gieo xuc xac tro choi", "dice die entertainment", "dice dice die entertainment con xuc xac gieo xuc x"),
    em!("⛽", "diesel", 1, "bơm bơm nhiên liệu diesel gas khí nhiên liệu trạm bơm bom bom nhien lieu diesel", "diesel fuel fuelpump", "diesel diesel fuel fuelpump bom bom nhien lieu die"),
    em!("☯", "difficult", 1, "âm đạo dương người theo đạo tôn giáo am dao duong", "difficult lives religion", "difficult difficult lives religion am dao duong ng"),
    em!("🦖", "dinosaur", 6, "khủng long khủng long bạo chúa khủng long bạo chúa khung long khung long bao chua khung long bao chua", "dinosaur rex t", "dinosaur dinosaur rex t khung long khung long bao "),
    em!("🍇", "dionysus", 5, "chùm nho hoa quả nho chum nho hoa qua nho", "dionysus fruit grape", "dionysus dionysus fruit grape chum nho hoa qua nho"),
    em!("🫠", "disappear", 7, "biến mất chất lỏng hòa tan mặt tan chảy tan chảy bien mat chat long hoa tan", "disappear dissolve embarrassed", "disappear disappear dissolve embarrassed bien mat "),
    em!("🙎", "disappointed", 1, "bĩu môi cáu kỉnh cử chỉ hờn dỗi người đang bĩu môi nhăn nhó thất vọng biu moi cau kinh cu chi", "disappointed downtrodden frown", "disappointed disappointed downtrodden frown biu mo"),
    em!("🤨", "disapproval", 6, "hoài nghi mặt với lông mày rướn lên ngờ vực hoai nghi mat voi long may ruon len ngo vuc", "disapproval disbelief distrust", "disapproval disapproval disbelief distrust hoai ng"),
    em!("🥏", "disc", 6, "đĩa bay trò chơi ném đĩa dia bay tro choi nem dia", "disc flying ultimate", "disc disc flying ultimate dia bay tro choi nem dia"),
    em!("♯", "dise", 1, "âm nhạc cao nốt thăng am nhac cao not", "diese diesis music", "dise diese diesis music am nhac cao not thang am n"),
    em!("🥸", "disguise", 6, "ẩn danh gián điệp kính lông mày mặt mặt trá hình mũi người ngụy trang râu ria mép an danh gian diep kinh", "disguise eyebrow face", "disguise disguise eyebrow face an danh gian diep k"),
    em!("🫳", "dismiss", 7, "bàn tay có lòng bàn tay hướng xuống đuổi thả xua xuỵt ban tay co long ban tay huong xuong duoi tha", "dismiss down drop", "dismiss dismiss down drop ban tay co long ban tay "),
    em!("🥽", "dive", 6, "bảo vệ mắt bơi hàn kính bảo hộ bao ve mat boi han", "dive eye goggles", "dive dive eye goggles bao ve mat boi han kinh bao "),
    em!("➗", "divide", 7, "÷ chia dấu toán ÷ chia dau", "÷ divide division", "divide ÷ divide division ÷ chia dau toan ÷ chia"),
    em!("🤿", "diving", 6, "bình dưỡng khí bình ôxy lặn mặt nạ lặn ống thở binh duong khi binh oxy lan", "diving mask scuba", "diving diving mask scuba binh duong khi binh oxy l"),
    em!("🪔", "diya", 7, "dầu đèn diya dau den diya", "diya lamp light", "diya diya lamp light dau den diya dau den diya"),
    em!("💫", "dizzy", 2, "choáng váng hài hước ngôi sao choang vang hai huoc ngoi sao", "comic dizzy shining", "dizzy comic dizzy shining choang vang hai huoc ngo"),
    em!("🧞", "djinn", 6, "chà đèn thần đèn thần điều ước huyền bí kỳ ảo ma thần thần thần đèn cha den than den than dieu uoc", "djinn fantasy genie", "djinn djinn fantasy genie cha den than den than di"),
    em!("⛔", "do", 1, "cấm cấm vào giao thông không cho phép lối vào cam cam vao giao thong", "do entry fail", "do do entry fail cam cam vao giao thong khong cho "),
    em!("💊", "doctor", 2, "bác sĩ bệnh thuốc viên thuốc vitamin bac si benh thuoc", "doctor drugs medicated", "doctor doctor drugs medicated bac si benh thuoc vi"),
    em!("📄", "document", 2, "tài liệu trang trang hướng lên trên tai lieu trang trang huong len tren", "document facing page", "document document facing page tai lieu trang trang"),
    em!("🦤", "dodo", 6, "chim cưu động vật gà gà dodo lớn mauritius tuyệt chủng chim cuu dong vat ga", "animal bird dodo", "dodo animal bird dodo chim cuu dong vat ga ga dodo"),
    em!("🐕", "dog", 7, "chó thú cưng cho thu cung", "animal animals dog", "dog animal animals dog cho thu cung cho thu cung"),
    em!("🐶", "dog_face", 7, "cún động vật mặt thú cưng cun dong vat mat", "adorbs animal dog", "dog_face adorbs animal dog cun dong vat mat thu cu"),
    em!("💵", "dollar_banknote", 2, "đô la hoá đơn tiền tiền giấy tiền giấy đô la tiền tệ do la hoa don tien", "bank banknote bill", "dollar_banknote bank banknote bill do la hoa don t"),
    em!("🐬", "dolphin", 7, "bãi biển cá heo chân chèo đại dương động vật bai bien ca heo chan cheo", "animal beach dolphin", "dolphin animal beach dolphin bai bien ca heo chan "),
    em!("⏳", "done", 7, "bộ định thời cát đồng hồ cát đồng hồ cát đang chảy bo dinh thoi cat dong ho cat", "done flowing hourglass", "done done flowing hourglass bo dinh thoi cat dong "),
    em!("🫏", "donkey", 7, "bướng bỉnh con la con lừa động vật động vật có vú lừa thồ buong binh con la con lua", "animal ass burro", "donkey animal ass burro buong binh con la con lua "),
    em!("🚪", "door", 7, "cửa cửa sau cửa trước cua cua sau cua truoc", "back closet door", "door back closet door cua cua sau cua truoc cua cu"),
    em!("🔯", "dotted", 3, "may mắn ngôi sao ngôi sao sáu cánh có dấu chấm may man ngoi sao ngoi sao sau canh co dau cham", "dotted fortune jewish", "dotted dotted fortune jewish may man ngoi sao ngoi"),
    em!("◌", "dotted_circle", 7, "hình tròn chấm chấm hinh tron cham cham", "circle dotted", "dotted_circle circle dotted hinh tron cham cham hi"),
    em!("🤷", "doubt", 6, "ai mà biết được có thể hững hờ không biết nghi ngờ người nhún vai nhún vai sao cũng được thờ ơ ai ma biet duoc co the hung ho", "doubt dunno guess", "doubt doubt dunno guess ai ma biet duoc co the hun"),
    em!("🍩", "doughnut", 5, "bánh rán vòng món tráng miệng ngọt banh ran vong mon trang mieng ngot", "breakfast dessert donut", "doughnut breakfast dessert donut banh ran vong mon"),
    em!("🕊", "dove", 3, "bay bồ câu chim hòa bình bay bo cau chim", "bird dove fly", "dove bird dove fly bay bo cau chim hoa binh bay bo"),
    em!("🔻", "down", 3, "đỏ hình học tam giác màu đỏ trỏ xuống dưới xuống do hinh hoc tam giac mau do tro xuong duoi", "down geometric pointed", "down down geometric pointed do hinh hoc tam giac m"),
    em!("⬇", "down_arrow", 3, "chính hướng mũi tên mũi tên xuống nam xuống chinh huong mui ten", "arrow cardinal direction", "down_arrow arrow cardinal direction chinh huong mu"),
    em!("↙", "down_left_arrow", 3, "hướng mũi tên mũi tên xuống bên trái nhiều hướng tây nam huong mui ten mui ten xuong ben trai", "arrow direction down-left", "down_left_arrow arrow direction down-left huong mu"),
    em!("↘", "down_right_arrow", 3, "đông nam hướng mũi tên mũi tên xuống bên phải nhiều hướng dong nam huong mui ten", "arrow direction down-right", "down_right_arrow arrow direction down-right dong n"),
    em!("▾", "downpointing", 7, "hình tam giác nhỏ đặc hướng xuống hinh tam giac nho dac huong xuong", "down-pointing filled small", "downpointing down-pointing filled small hinh tam g"),
    em!("↧", "downwards_arrow_from_bar", 3, "mũi tên hướng xuống từ thanh mui ten huong xuong tu thanh", "arrow bar downwards", "downwards_arrow_from_bar arrow bar downwards mui t"),
    em!("🔽", "downwards_button", 3, "đỏ mũi tên nút nút đi xuống xuống do mui ten nut", "arrow button down", "downwards_button arrow button down do mui ten nut "),
    em!("↡", "downwards_two_headed_arrow", 3, "mũi tên hướng xuống hai đầu mui ten huong xuong hai dau", "arrow downwards headed", "downwards_two_headed_arrow arrow downwards headed "),
    em!("🐉", "dragon", 7, "động vật hiệp sĩ rồng truyện cổ tích dong vat hiep si rong", "animal dragon fairy", "dragon animal dragon fairy dong vat hiep si rong t"),
    em!("🐲", "dragon_face", 7, "khuôn mặt mặt rồng rồng truyện cổ tích khuon mat mat rong rong", "animal dragon face", "dragon_face animal dragon face khuon mat mat rong "),
    em!("🌜", "dreams", 4, "mặt mặt trăng phần tư trăng hạ huyền hình mặt người mat mat trang phan tu", "dreams face last", "dreams dreams face last mat mat trang phan tu tran"),
    em!("👗", "dress", 2, "mua sắm quần áo váy mua sam quan ao vay", "clothes clothing dress", "dress clothes clothing dress mua sam quan ao vay m"),
    em!("🥛", "drink", 6, "cốc đồ uống sữa coc do uong sua", "drink glass milk", "drink drink glass milk coc do uong sua coc do uong"),
    em!("🚰", "drinking", 7, "nước uống uống được nuoc uong uong duoc", "drinking potable water", "drinking drinking potable water nuoc uong uong duo"),
    em!("🫟", "drip", 7, "bắn tung tóe ngày lễ sơn tràn vết ố ban tung toe ngay le son", "drip holi ink", "drip drip holi ink ban tung toe ngay le son tran v"),
    em!("🤤", "drooling", 6, "chảy dãi mặt mặt chảy dãi chay dai mat mat chay dai", "drooling face", "drooling drooling face chay dai mat mat chay dai c"),
    em!("🚦", "drove", 7, "biển báo đèn đèn giao thông dọc giao thông bien bao den den giao thong doc", "drove intersection light", "drove drove intersection light bien bao den den gi"),
    em!("🥁", "drum", 6, "dùi trống nhạc trống dui trong nhac trong", "drum drumsticks music", "drum drum drumsticks music dui trong nhac trong du"),
    em!("🚱", "dry", 7, "không dùng để uống không uống được nước nước không uống được khong dung de uong khong uong duoc nuoc", "dry non-drinking non-potable", "dry dry non-drinking non-potable khong dung de uon"),
    em!("🦆", "duck", 6, "chim động vật vịt chim dong vat vit", "animal bird duck", "duck animal bird duck chim dong vat vit chim dong "),
    em!("🥟", "dumpling", 6, "bánh bao sủi cảo banh bao sui cao", "dumpling empanada gyōza", "dumpling dumpling empanada gyōza banh bao sui cao"),
    em!("🥵", "dying", 6, "đỏ mặt đổ mồ hôi mặt nóng nóng sốc nhiệt sốt do mat do mo hoi mat nong", "dying face feverish", "dying dying face feverish do mat do mo hoi mat non"),
    em!("🧨", "dynamite", 6, "nổ pháo pháo hoa thuốc nổ no phao phao hoa", "dynamite explosive fire", "dynamite dynamite explosive fire no phao phao hoa "),
    em!("📧", "e_mail", 2, "email thư email thu", "e-mail email letter", "e_mail e-mail email letter email thu email thu"),
    em!("🦅", "eagle", 6, "chim đại bàng chim dai bang", "animal bird eagle", "eagle animal bird eagle chim dai bang chim dai ban"),
    em!("👂", "ear", 7, "âm thanh cơ thể nghe tai am thanh co the nghe", "body ear ears", "ear body ear ears am thanh co the nghe tai am than"),
    em!("🎧", "earbud", 5, "âm thanh tai nghe am thanh tai nghe", "earbud headphone sound", "earbud earbud headphone sound am thanh tai nghe am"),
    em!("🌐", "earth", 4, "địa cầu internet kinh tuyến thế giới trái đất ttoàn thế giới web dia cau internet kinh tuyen", "earth globe internet", "earth earth globe internet dia cau internet kinh t"),
    em!("🥄", "eat", 6, "bộ đồ ăn thìa bo do an thia", "eat spoon tableware", "eat eat spoon tableware bo do an thia bo do an thi"),
    em!("🥚", "egg", 6, "bữa sáng đồ ăn trứng bua sang do an trung", "breakfast egg food", "egg breakfast egg food bua sang do an trung bua sa"),
    em!("🕗", "eight_o_clock", 3, "00 8 8:00 đồng hồ giờ tám 00 8 8:00", "8 8:00 clock", "eight_o_clock 8 8:00 clock 00 8 8:00 dong ho gio t"),
    em!("🕣", "eight_thirty", 3, "8 8:30 ba mươi đồng hồ tám tám giờ ba mươi phút 8 8:30 ba muoi", "30 8 8:30", "eight_thirty 30 8 8:30 8 8:30 ba muoi dong ho tam "),
    em!("♪", "eighth", 1, "âm nhạc móc đơn nốt nốt móc đơn phần tám am nhac moc don not", "eighth music note", "eighth eighth music note am nhac moc don not not m"),
    em!("✴", "eightpointed", 7, "ngôi sao ngôi sao tám cánh ngoi sao ngoi sao tam canh", "* eight-pointed star", "eightpointed * eight-pointed star ngoi sao ngoi sa"),
    em!("⏏", "eject_button", 7, "nút tháo tháo nut thao thao", "button eject", "eject_button button eject nut thao thao nut thao t"),
    em!("🔌", "electric", 3, "điện phích cắm điện dien phich cam dien", "electric electricity plug", "electric electric electricity plug dien phich cam "),
    em!("🐘", "elephant", 7, "động vật voi dong vat voi", "animal elephant", "elephant animal elephant dong vat voi dong vat voi"),
    em!("🛗", "elevator", 7, "kéo lên khả năng tiếp cận nhấc thang máy keo len kha nang tiep can nhac", "accessibility elevator hoist", "elevator accessibility elevator hoist keo len kha "),
    em!("🕚", "eleven_o_clock", 3, "00 11 11:00 đồng hồ giờ mười một mười một giờ 00 11 11:00", "11 11:00 clock", "eleven_o_clock 11 11:00 clock 00 11 11:00 dong ho "),
    em!("🕦", "eleven_thirty", 3, "11 11:30 ba mươi đồng hồ mười một mười một giờ ba mươi phút 11 11:30 ba muoi", "11 11:30 30", "eleven_thirty 11 11:30 30 11 11:30 ba muoi dong ho"),
    em!("🧝", "elf", 6, "cổ tích kỳ ảo phép thuật thần bí tộc tiên yêu ma yêu tinh co tich ky ao phep thuat", "elf elves enchantment", "elf elf elves enchantment co tich ky ao phep thuat"),
    em!("✉", "email", 7, "email phong bì thư email phong bi thu", "e-mail email envelope", "email e-mail email envelope email phong bi thu ema"),
    em!("🙈", "embarrassed", 1, "cấm điều xấu khỉ khỉ không nhìn điều xấu mặt nhìn cam dieu xau khi", "embarrassed evil face", "embarrassed embarrassed evil face cam dieu xau khi"),
    em!("🪡", "embroidery", 7, "chỉ khâu khâu kim may may đo thêu chi khau khau kim", "embroidery needle sew", "embroidery embroidery needle sew chi khau khau kim"),
    em!("🦺", "emergency", 6, "an toàn áo áo bảo hộ cứu hộ khẩn cấp an toan ao ao bao ho", "emergency safety vest", "emergency emergency safety vest an toan ao ao bao "),
    em!("💖", "emotion", 2, "bị kích thích lấp lánh trái tim lấp lánh bi kich thich lap lanh trai tim lap lanh", "143 emotion excited", "emotion 143 emotion excited bi kich thich lap lanh"),
    em!("🔚", "end_arrow", 3, "end mũi tên mũi tên end end mui ten mui ten end", "arrow end", "end_arrow arrow end end mui ten mui ten end end mu"),
    em!("🚒", "engine", 7, "động cơ lửa xe cứu hỏa xe tải dong co lua xe cuu hoa", "engine fire truck", "engine engine fire truck dong co lua xe cuu hoa xe"),
    em!("😡", "enraged_face", 1, "cơn thịnh nộ điên đỏ hờn dỗi mặt mặt hờn dỗi tức giận con thinh no dien do", "anger angry enraged", "enraged_face anger angry enraged con thinh no dien"),
    em!("🎣", "entertainment", 5, "cá cần câu cần câu cá giải trí thể thao ca can cau can cau ca", "entertainment fish fishing", "entertainment entertainment fish fishing ca can ca"),
    em!("🚫", "entry", 7, "bị cấm cấm không không có lối vào bi cam cam khong", "entry forbidden no", "entry entry forbidden no bi cam cam khong khong co"),
    em!("🧧", "envelope", 6, "bao lì xì chúc may mắn hồng bao lì xì quà tặng tiền bao li xi chuc may man hong bao", "envelope gift good", "envelope envelope gift good bao li xi chuc may man"),
    em!("📩", "envelope_with_arrow", 2, "email mũi tên phong bì phong bì với mũi tên thư đi email mui ten phong bi", "arrow communication down", "envelope_with_arrow arrow communication down email"),
    em!("😱", "epic", 1, "kinh sợ la hét mặt mặt la hét kinh hãi sợ sợ hãi kinh so la het mat", "epic face fear", "epic epic face fear kinh so la het mat mat la het "),
    em!("🌋", "eruption", 4, "núi núi lửa phun trào thiên nhiên nui nui lua phun trao", "eruption mountain nature", "eruption eruption mountain nature nui nui lua phun"),
    em!("🐑", "ewe", 7, "bồng bềnh cái cừu cừu non động vật lông cừu nông trại bong benh cai cuu", "animal baa ewe", "ewe animal baa ewe bong benh cai cuu cuu non dong "),
    em!("🤩", "excited", 6, "cười toét mắt mặt ngôi sao ngưỡng mộ cuoi toet mat mat", "excited eyes face", "excited excited eyes face cuoi toet mat mat ngoi s"),
    em!("⁉", "exclamation", 7, "chấm câu chấm hỏi chấm than dấu dấu chấm than và dấu chấm hỏi cham cau cham hoi cham than", "! !? ?", "exclamation ! !? ? cham cau cham hoi cham than dau"),
    em!("🙆", "exercise", 1, "cử chỉ đồng ý người ra hiệu đồng ý ok tay thể dục cu chi dong y nguoi ra hieu dong y", "exercise gesture gesturing", "exercise exercise gesture gesturing cu chi dong y "),
    em!("🔬", "experiment", 3, "dụng cụ khoa học kính hiển vi kính hiển vị thí nghiệm dung cu khoa hoc kinh hien vi", "experiment lab microscope", "experiment experiment lab microscope dung cu khoa "),
    em!("😑", "expressionless_face", 1, "không diễn cảm mặt mặt vô cảm thản nhiên vô cảm khong dien cam mat mat vo cam", "awkward dead expressionless", "expressionless_face awkward dead expressionless kh"),
    em!("🧯", "extinguish", 6, "bình chữa cháy chữa cháy cứu hỏa dập dập tắt lửa binh chua chay chua chay cuu hoa", "extinguish extinguisher fire", "extinguish extinguish extinguisher fire binh chua "),
    em!("🙄", "eyeroll", 1, "cái gì vậy đu đưa không quan tâm mắt mặt mặt có mắt đu đưa sao cũng được cai gi vay du dua khong quan tam", "eyeroll eyes face", "eyeroll eyeroll eyes face cai gi vay du dua khong "),
    em!("👀", "eyes", 7, "đôi mắt mắt mặt doi mat mat mat", "body eye eyes", "eyes body eye eyes doi mat mat mat doi mat mat mat"),
    em!("🤧", "face", 6, "cúm hắt hơi mặt mặt hắt hơi sức khỏe cum hat hoi mat", "face fever flu", "face face fever flu cum hat hoi mat mat hat hoi su"),
    em!("😘", "face_blowing_a_kiss", 1, "hôn mặt mặt đang hôn gió hon mat mat dang hon gio", "adorbs bae blowing", "face_blowing_a_kiss adorbs bae blowing hon mat mat"),
    em!("🤭", "face_with_hand_over_mouth", 6, "mặt với tay che miệng tay che miệng cười xin lỗi mat voi tay che mieng tay che mieng cuoi xin loi", "face giggle giggling", "face_with_hand_over_mouth face giggle giggling mat"),
    em!("😷", "face_with_medical_mask", 1, "bác sĩ lạnh mặt mặt đeo khẩu trang y tế mặt nạ ốm bac si lanh mat", "cold dentist dermatologist", "face_with_medical_mask cold dentist dermatologist "),
    em!("😤", "face_with_steam_from_nose", 1, "chiến thắng hân hoan không vui mặt mặt có mũi đang phì hơi tức giận chien thang han hoan khong vui", "anger angry face", "face_with_steam_from_nose anger angry face chien t"),
    em!("🤒", "face_with_thermometer", 6, "mặt mặt có miệng ngậm nhiệt kế mệt nhiệt kế ốm mat mat co mieng ngam nhiet ke met", "face ill sick", "face_with_thermometer face ill sick mat mat co mie"),
    em!("😛", "face_with_tongue", 1, "lưỡi mặt mặt lè lưỡi luoi mat mat le luoi", "awesome cool face", "face_with_tongue awesome cool face luoi mat mat le"),
    em!("😶", "face_without_mouth", 1, "ít nói mặt mặt không có miệng miệng yên lặng it noi mat mat khong co mieng", "awkward blank expressionless", "face_without_mouth awkward blank expressionless it"),
    em!("🏭", "factory", 5, "nhà máy tòa nhà nha may toa nha", "building factory", "factory building factory nha may toa nha nha may t"),
    em!("🧚", "fairy", 6, "cánh tiên kỳ ảo oberon puck thần thoại thần tiên tiên titania canh tien ky ao oberon", "fairy fairytale fantasy", "fairy fairy fairytale fantasy canh tien ky ao ober"),
    em!("🥙", "falafel", 6, "bánh mỳ dẹt bánh mỳ gyro bánh mỳ kẹp thịt đồ ăn falafel nhồi banh my det banh my gyro banh my kep thit", "falafel flatbread food", "falafel falafel flatbread food banh my det banh my"),
    em!("🍂", "fallen_leaf", 5, "lá rụng thực vật la rung thuc vat", "autumn fall fallen", "fallen_leaf autumn fall fallen la rung thuc vat la"),
    em!("🍁", "falling", 5, "lá cây lá phong rụng la cay la phong rung", "falling leaf maple", "falling falling leaf maple la cay la phong rung la"),
    em!("👪", "family", 2, "gia đình trẻ em gia dinh tre em", "child family", "family child family gia dinh tre em gia dinh tre e"),
    em!("🧙", "fantasy", 6, "bà cốt đạo sĩ đồng cốt kỳ ảo pháp sư phép thuật phù thủy thần chú thầy phù thuỷ triệu hồi ba cot dao si dong cot", "fantasy mage magic", "fantasy fantasy mage magic ba cot dao si dong cot "),
    em!("🍟", "fast", 5, "đồ ăn đồ ăn nhanh khoai tây chiên kiểu pháp do an do an nhanh khoai tay chien", "fast food french", "fast fast food french do an do an nhanh khoai tay "),
    em!("⏬", "fast_down_button", 7, "kép mũi tên mũi tên kép nút xuống nhanh xuống kep mui ten mui ten kep", "arrow button double", "fast_down_button arrow button double kep mui ten m"),
    em!("⏩", "fast_forward_button", 7, "kép mũi tên mũi tên kép nhanh nút tua đi nhanh phía trước tua đi kep mui ten mui ten kep", "arrow button double", "fast_forward_button arrow button double kep mui te"),
    em!("⏪", "fast_reverse_button", 7, "kép mũi tên mũi tên kép nút tua lại nhanh tua lại kep mui ten mui ten kep", "arrow button double", "fast_reverse_button arrow button double kep mui te"),
    em!("⏫", "fast_up_button", 7, "kép mũi tên mũi tên kép nút lên nhanh kep mui ten mui ten kep", "arrow button double", "fast_up_button arrow button double kep mui ten mui"),
    em!("🪶", "feather", 7, "bộ lông chim chuyến bay lông chim nhẹ bo long chim chuyen bay", "bird feather flight", "feather bird feather flight bo long chim chuyen ba"),
    em!("🐾", "feet", 7, "bàn chân chân dấu dấu chân móng vuốt ban chan chan dau", "feet paw paws", "feet feet paw paws ban chan chan dau dau chan mong"),
    em!("♀", "female", 1, "ký hiệu nữ phụ nữ ky hieu nu phu nu", "female sign woman", "female female sign woman ky hieu nu phu nu ky hieu"),
    em!("🤺", "fencer", 6, "đấu kiếm kiếm người đánh kiếm người đấu kiếm dau kiem kiem nguoi danh kiem", "fencer fencing person", "fencer fencer fencing person dau kiem kiem nguoi d"),
    em!("🎡", "ferris_wheel", 5, "bánh xe công viên giải trí đu quay vòng đu quay banh xe cong vien giai tri du quay", "amusement ferris park", "ferris_wheel amusement ferris park banh xe cong vi"),
    em!("⛴", "ferry", 1, "hành khách phà thuyền hanh khach pha thuyen", "boat ferry passenger", "ferry boat ferry passenger hanh khach pha thuyen h"),
    em!("💁", "fetch", 2, "giúp hất tóc mách nước mỉa mai nghiêm túc người ra hiệu trợ giúp tay thông tin tươi tắn vuốt tóc giup hat toc mach nuoc", "fetch flick flip", "fetch fetch flick flip giup hat toc mach nuoc mia "),
    em!("🏑", "field_hockey", 5, "cây gậy khúc côn cầu trên cỏ quả bóng sân trò chơi cay gay khuc con cau tren co qua bong", "ball field game", "field_hockey ball field game cay gay khuc con cau "),
    em!("📁", "file", 2, "tệp thư mục thư mục tệp tep thu muc thu muc tep", "file folder", "file file folder tep thu muc thu muc tep tep thu m"),
    em!("◣", "filled", 7, "hình tam giác phía dưới bên trái đặc hinh tam giac phia duoi ben trai dac", "filled left lower", "filled filled left lower hinh tam giac phia duoi b"),
    em!("●", "filled_circle", 7, "chấm tròn hình tròn cham tron hinh tron", "circle filled", "filled_circle circle filled cham tron hinh tron ch"),
    em!("◆", "filled_diamond", 7, "hình kim cương đặc hinh kim cuong dac", "diamond filled", "filled_diamond diamond filled hinh kim cuong dac h"),
    em!("▼", "filled_down_pointing_triangle", 7, "kín mũi tên tam giác tam giác hướng xuống xuống kin mui ten tam giac", "arrow down down-pointing", "filled_down_pointing_triangle arrow down down-poin"),
    em!("◄", "filled_left_pointing_pointer", 7, "con trỏ đặc hướng sang trái con tro dac huong sang trai", "filled left-pointing pointer", "filled_left_pointing_pointer filled left-pointing "),
    em!("◂", "filled_left_pointing_small", 7, "hình tam giác nhỏ đặc hướng sang trái hinh tam giac nho dac huong sang trai", "filled left-pointing small", "filled_left_pointing_small filled left-pointing sm"),
    em!("◢", "filled_lower_right_triangle", 7, "hình tam giác phía dưới bên phải đặc hinh tam giac phia duoi ben phai dac", "filled lower right", "filled_lower_right_triangle filled lower right hin"),
    em!("▰", "filled_parallelogram", 7, "hình bình hành đặc hinh binh hanh dac", "filled parallelogram", "filled_parallelogram filled parallelogram hinh bin"),
    em!("▬", "filled_rectangle", 7, "hình chữ nhật đặc hinh chu nhat dac", "filled rectangle", "filled_rectangle filled rectangle hinh chu nhat da"),
    em!("►", "filled_right_pointing_pointer", 7, "con trỏ đặc hướng sang phải con tro dac huong sang phai", "filled pointer right-pointing", "filled_right_pointing_pointer filled pointer right"),
    em!("▸", "filled_right_pointing_small", 7, "hình tam giác nhỏ đặc hướng sang phải hinh tam giac nho dac huong sang phai", "filled right-pointing small", "filled_right_pointing_small filled right-pointing "),
    em!("◙", "filled_square_containing_hollow", 7, "hình tròn rỗng ngược hình vuông đặc chứa hình tròn rỗng hinh tron rong nguoc hinh vuong dac chua hinh tron rong", "circle containing filled", "filled_square_containing_hollow circle containing "),
    em!("▴", "filled_up_pointing_small", 7, "hình tam giác nhỏ đặc hướng lên hinh tam giac nho dac huong len", "filled small triangle", "filled_up_pointing_small filled small triangle hin"),
    em!("▲", "filled_up_pointing_triangle", 7, "kín lên mũi tên tam giác tam giác hướng lên kin len mui ten", "arrow filled triangle", "filled_up_pointing_triangle arrow filled triangle "),
    em!("◤", "filled_upper_left_triangle", 7, "hình tam giác phía trên bên trái đặc hinh tam giac phia tren ben trai dac", "filled left triangle", "filled_upper_left_triangle filled left triangle hi"),
    em!("◥", "filled_upper_right_triangle", 7, "hình tam giác phía trên bên phải đặc hinh tam giac phia tren ben phai dac", "filled right triangle", "filled_upper_right_triangle filled right triangle "),
    em!("▮", "filled_vertical_rectangle", 7, "hình chữ nhật dọc đặc hinh chu nhat doc dac", "filled rectangle vertical", "filled_vertical_rectangle filled rectangle vertica"),
    em!("📽", "film_projector", 2, "máy chiếu máy chiếu phim phim rạp chiếu phim video may chieu may chieu phim phim", "cinema film movie", "film_projector cinema film movie may chieu may chi"),
    em!("🖐", "finger", 3, "dừng ngón tay tay tay xòe ngón giơ lên xòe dung ngon tay tay", "finger fingers hand", "finger finger fingers hand dung ngon tay tay tay x"),
    em!("🤟", "fingers", 6, "anh yêu em ba ngón tay cử chỉ yêu nhau tay anh yeu em ba ngon tay cu chi yeu nhau", "fingers gesture hand", "fingers fingers gesture hand anh yeu em ba ngon ta"),
    em!("🔥", "fire", 3, "dụng cụ lửa ngọn lửa dung cu lua ngon lua hot", "af burn fire", "fire af burn fire dung cu lua ngon lua dung cu lua"),
    em!("🌓", "first", 4, "mặt trăng phần tư trăng thượng huyền mat trang phan tu trang thuong huyen", "first moon quarter", "first first moon quarter mat trang phan tu trang t"),
    em!("🌛", "first_quarter_moon_face", 4, "mặt phần tư trăng trăng thượng huyền hình mặt người mat phan tu trang", "face first moon", "first_quarter_moon_face face first moon mat phan t"),
    em!("🐟", "fish", 7, "cá cung hoàng đạo cung song ngư ca cung hoang dao cung song ngu", "animal dinner fish", "fish animal dinner fish ca cung hoang dao cung son"),
    em!("🍥", "fish_cake_with_swirl", 5, "bánh bánh cá có hình xoắn bánh ngọt cá xoáy banh banh ca co hinh xoan banh ngot", "cake fish food", "fish_cake_with_swirl cake fish food banh banh ca c"),
    em!("🤛", "fist", 6, "hướng trái nắm đấm nắm đấm hướng phía trái huong trai nam dam nam dam huong phia trai", "fist left-facing leftwards", "fist fist left-facing leftwards huong trai nam dam"),
    em!("✋", "five", 7, "bàn tay giơ lên dừng lại tay ban tay gio len dung lai tay", "5 five hand", "five 5 five hand ban tay gio len dung lai tay ban "),
    em!("🕔", "five_o_clock", 3, "00 5 5:00 đồng hồ giờ năm 00 5 5:00", "5 5:00 clock", "five_o_clock 5 5:00 clock 00 5 5:00 dong ho gio na"),
    em!("🕠", "five_thirty", 3, "5 5:30 ba mươi đồng hồ năm năm giờ ba mươi phút 5 5:30 ba muoi", "30 5 5:30", "five_thirty 30 5 5:30 5 5:30 ba muoi dong ho nam n"),
    em!("⛳", "flag", 1, "cờ trong lỗ gôn lỗ thể thao co trong lo gon lo", "flag golf hole", "flag flag golf hole co trong lo gon lo the thao co"),
    em!("🦩", "flamingo", 6, "hồng hạc nhiệt đới rực rỡ hong hac nhiet doi ruc ro", "animal bird flamboyant", "flamingo animal bird flamboyant hong hac nhiet doi"),
    em!("🔦", "flashlight", 3, "ánh sáng đèn pin điện dụng cụ anh sang den pin dien", "electric flashlight light", "flashlight electric flashlight light anh sang den "),
    em!("🪛", "flathead", 7, "bắt vít đầu phẳng dụng cụ tua vít bat vit dau phang dung cu", "flathead handy screw", "flathead flathead handy screw bat vit dau phang du"),
    em!("🧄", "flavoring", 6, "gia vị tỏi gia vi toi", "flavoring garlic", "flavoring flavoring garlic gia vi toi gia vi toi"),
    em!("⚜", "fleurdelis", 1, "hiệp sĩ hoa bách hợp hoa diên vĩ hiep si hoa bach hop hoa dien vi", "fleur-de-lis knights", "fleurdelis fleur-de-lis knights hiep si hoa bach h"),
    em!("💾", "floppy_disk", 2, "đĩa máy tính mềm dia may tinh mem", "computer disk floppy", "floppy_disk computer disk floppy dia may tinh mem "),
    em!("🌺", "flower", 4, "hoa hoa dâm bụt thực vật hoa hoa dam but thuc vat", "flower hibiscus plant", "flower flower hibiscus plant hoa hoa dam but thuc "),
    em!("🪀", "fluctuate", 7, "dao động đồ chơi yo-yo dao dong do choi yo-yo", "fluctuate toy yo-yo", "fluctuate fluctuate toy yo-yo dao dong do choi yo-"),
    em!("🪰", "fly", 7, "bệnh con ruồi côn trùng động vật giòi thối rữa benh con ruoi con trung", "animal disease fly", "fly animal disease fly benh con ruoi con trung don"),
    em!("🛸", "flying_saucer", 7, "đĩa bay người ngoài hành tinh ufo dia bay nguoi ngoai hanh tinh ufo", "aliens extra flying", "flying_saucer aliens extra flying dia bay nguoi ng"),
    em!("🌫", "fog", 4, "mây sương mù thời tiết may suong mu thoi tiet", "cloud fog weather", "fog cloud fog weather may suong mu thoi tiet may s"),
    em!("🌁", "foggy", 4, "có sương thời tiết co suong thoi tiet", "fog foggy", "foggy fog foggy co suong thoi tiet co suong thoi t"),
    em!("🥝", "food", 6, "hoa quả kiwi quả kiwi thức ăn hoa qua kiwi qua kiwi", "food fruit kiwi", "food food fruit kiwi hoa qua kiwi qua kiwi thuc an"),
    em!("🙅", "forbidden", 1, "cấm cử chỉ không bao giờ không cho phép không đời nào người ra hiệu phản đối tay cam cu chi khong bao gio", "forbidden gesture hand", "forbidden forbidden gesture hand cam cu chi khong "),
    em!("♾", "forever", 1, "mãi mãi toàn cầu vô cực vô tận mai mai toan cau vo cuc", "forever infinity unbounded", "forever forever infinity unbounded mai mai toan ca"),
    em!("🍽", "fork_and_knife_with_plate", 5, "dao đĩa dĩa và dao với đĩa nấu nướng nĩa dao dia dia va dao voi dia", "cooking dinner eat", "fork_and_knife_with_plate cooking dinner eat dao d"),
    em!("🤵", "formal", 6, "bộ vest chú rể người người mặc bộ vest bo vest chu re nguoi", "formal person tuxedo", "formal formal person tuxedo bo vest chu re nguoi n"),
    em!("⛲", "fountain", 1, "đài phun nước dai phun nuoc", "fountain", "fountain fountain dai phun nuoc dai phun nuoc"),
    em!("🖋", "fountain_pen", 3, "bút máy but may", "fountain pen", "fountain_pen fountain pen but may but may"),
    em!("🕓", "four_o_clock", 3, "00 4 4:00 bốn đồng hồ giờ 00 4 4:00", "4 4:00 clock", "four_o_clock 4 4:00 clock 00 4 4:00 bon dong ho gi"),
    em!("🕟", "four_thirty", 3, "4 4:30 ba mươi bốn bốn giờ ba mươi phút đồng hồ 4 4:30 ba muoi", "30 4 4:30", "four_thirty 30 4 4:30 4 4:30 ba muoi bon bon gio b"),
    em!("🦊", "fox", 6, "cáo động vật mặt cao dong vat mat", "animal face fox", "fox animal face fox cao dong vat mat cao dong vat "),
    em!("🖼", "framed_picture", 3, "bảo tàng khung nghệ thuật tranh tranh trong khung bao tang khung nghe thuat", "art frame framed", "framed_picture art frame framed bao tang khung ngh"),
    em!("🆓", "free_button", 7, "free nút free free nut free", "button free", "free_button button free free nut free free nut fre"),
    em!("🏊", "freestyle", 5, "ba môn phối hợp bơi bơi tự do người bơi người đàn ông bơi lội thể thao vận động viên bơi lội ba mon phoi hop boi boi tu do", "freestyle person sport", "freestyle freestyle person sport ba mon phoi hop b"),
    em!("🍤", "fried", 5, "chiên món sốt cá cua tôm tôm tôm hùm chien mon sot ca cua tom tom", "fried prawn shrimp", "fried fried prawn shrimp chien mon sot ca cua tom "),
    em!("🐸", "frog", 7, "ếch mặt ech mat", "animal face frog", "frog animal face frog ech mat ech mat"),
    em!("🐥", "front_facing_baby_chick", 7, "chim gà gà con mặt trước gà con chim ga ga con", "animal baby bird", "front_facing_baby_chick animal baby bird chim ga g"),
    em!("☹", "frowning_face", 1, "cau mày mặt mặt buồn mặt cau mày cau may mat mat buon", "face frown frowning", "frowning_face face frown frowning cau may mat mat "),
    em!("🍑", "fruit", 5, "đào hoa quả dao hoa qua", "fruit peach", "fruit fruit peach dao hoa qua dao hoa qua"),
    em!("🗻", "fuji", 3, "núi núi phú sĩ phú sĩ nui nui phu si phu si", "fuji mount mountain", "fuji fuji mount mountain nui nui phu si phu si nui"),
    em!("🌕", "full", 4, "mặt trăng trăng tròn tròn mat trang trang tron tron", "full moon space", "full full moon space mat trang trang tron tron mat"),
    em!("🌝", "full_moon_face", 4, "khuôn mặt trăng tròn mặt mặt trăng sáng tròn khuon mat trang tron mat mat trang", "bright face full", "full_moon_face bright face full khuon mat trang tr"),
    em!("🍄", "fungus", 5, "nấm thực vật nam thuc vat", "fungus mushroom toadstool", "fungus fungus mushroom toadstool nam thuc vat nam "),
    em!("🏒", "game", 5, "băng gậy khúc côn cầu khúc côn cầu trên băng trận đấu bang gay khuc con cau", "game hockey ice", "game game hockey ice bang gay khuc con cau khuc co"),
    em!("🌈", "gay", 4, "cầu vồng chuyển giới đồng tính lưỡng tính mưa thời tiết tự nhiên cau vong chuyen gioi dong tinh", "gay genderqueer glbt", "gay gay genderqueer glbt cau vong chuyen gioi dong"),
    em!("🪎", "gem", 7, "bạc chiến lợi phẩm đá quý đồ trang sức đồ vật có giá trị giải thưởng sự giàu có tiền vàng bac chien loi pham da quy", "gem gold jewels", "gem gem gold jewels bac chien loi pham da quy do t"),
    em!("💎", "gem_stone", 2, "đá quý đồ nữ trang kim cương viên ngọc da quy do nu trang kim cuong", "diamond engagement gem", "gem_stone diamond engagement gem da quy do nu tran"),
    em!("♊", "gemini", 1, "cung hoàng đạo lá số tử vi song sinh song tử cung hoang dao la so tu vi song sinh", "gemini horoscope twins", "gemini gemini horoscope twins cung hoang dao la so"),
    em!("⬜", "geometric", 3, "hình học hình vuông hình vuông lớn màu trắng hinh hoc hinh vuong hinh vuong lon mau trang", "geometric large square", "geometric geometric large square hinh hoc hinh vuo"),
    em!("🙋", "gesture", 1, "chọn tôi đi cử chỉ giơ tay nâng lên người giơ cao tay người vui vẻ giơ cao tay ở bên này tay tôi có thể giúp tôi muốn hỏi vui vẻ chon toi di cu chi gio tay", "gesture hand here", "gesture gesture hand here chon toi di cu chi gio t"),
    em!("🌖", "gibbous", 4, "cuối tháng mặt trăng trăng khuyết trăng khuyết cuối tháng cuoi thang mat trang trang khuyet", "gibbous moon space", "gibbous gibbous moon space cuoi thang mat trang tr"),
    em!("🦰", "ginger", 6, "tóc đỏ tóc màu cam đỏ tóc màu đỏ toc do toc mau cam do toc mau do", "ginger hair red", "ginger ginger hair red toc do toc mau cam do toc m"),
    em!("🫚", "ginger_root", 7, "bia củ củ gừng gia vị rễ sức khỏe thảo mộc tự nhiên bia cu cu gung", "beer ginger health", "ginger_root beer ginger health bia cu cu gung gia "),
    em!("🦒", "giraffe", 6, "đốm hươu cao cổ dom huou cao co", "animal giraffe spots", "giraffe animal giraffe spots dom huou cao co dom h"),
    em!("🔍", "glass", 3, "dụng cụ kính kính phóng đại nghiêng sang trái phóng đại tìm kiếm dung cu kinh kinh phong dai nghieng sang trai", "glass lab left", "glass glass lab left dung cu kinh kinh phong dai n"),
    em!("👓", "glasses", 2, "đeo kính kính mắt quần áo deo kinh kinh mat", "clothing eye eyeglasses", "glasses clothing eye eyeglasses deo kinh kinh mat "),
    em!("🌟", "glittery", 4, "chiếu sáng lấp lánh ngôi sao ngôi sao lấp lánh phát sáng chieu sang lap lanh ngoi sao", "glittery glow glowing", "glittery glittery glow glowing chieu sang lap lanh"),
    em!("🧤", "gloves", 6, "găng tay tay gang tay tay", "gloves hand", "gloves gloves hand gang tay tay gang tay tay"),
    em!("🥅", "goal", 6, "gôn khung thành lưới gon khung thanh luoi", "goal net", "goal goal net gon khung thanh luoi gon khung thanh"),
    em!("🐐", "goat", 7, "cung hoàng đạo cung ma kết dê động vật nông trại sữa cung hoang dao cung ma ket de", "animal capricorn farm", "goat animal capricorn farm cung hoang dao cung ma "),
    em!("👺", "goblin", 2, "mặt quái vật sinh vật truyện cổ tích tưởng tượng yêu tinh mat quai vat sinh vat", "angry creature face", "goblin angry creature face mat quai vat sinh vat t"),
    em!("🦸", "good", 6, "anh hùng người người dơi nữ anh hùng siêu anh hùng siêu năng lực tốt anh hung nguoi nguoi doi", "good hero superhero", "good good hero superhero anh hung nguoi nguoi doi "),
    em!("🪿", "goose", 7, "cầm điểu chim con gà con ngỗng con vịt đàn đàn ngỗng động vật kêu khờ dại ngây ngô cam dieu chim con ga", "animal bird duck", "goose animal bird duck cam dieu chim con ga con ng"),
    em!("🦍", "gorilla", 6, "động vật khỉ đột dong vat khi dot", "animal gorilla", "gorilla animal gorilla dong vat khi dot dong vat k"),
    em!("🎓", "graduation_cap", 5, "cái mũ lễ kỷ niệm mũ tốt nghiệp quần áo tốt nghiệp cai mu le ky niem mu tot nghiep", "cap celebration clothing", "graduation_cap cap celebration clothing cai mu le "),
    em!("🦳", "gray", 6, "bạc tóc trắng xám bac toc trang", "gray hair old", "gray gray hair old bac toc trang xam bac toc trang"),
    em!("🟩", "green", 7, "hình vuông hình vuông màu xanh lá cây màu xanh lá cây ô vuông xanh lá xanh lục hinh vuong hinh vuong mau xanh la cay mau xanh la cay", "green square", "green green square hinh vuong hinh vuong mau xanh "),
    em!("🍏", "green_apple", 5, "hoa quả táo xanh hoa qua tao xanh", "apple fruit green", "green_apple apple fruit green hoa qua tao xanh hoa"),
    em!("📗", "green_book", 2, "giáo dục sách sách màu lục thư viện xanh lục giao duc sach sach mau luc", "book education fantasy", "green_book book education fantasy giao duc sach sa"),
    em!("🟢", "green_circle", 7, "hình tròn hình tròn màu xanh lá cây màu xanh lá cây vòng tròn xanh lá xanh lục hinh tron hinh tron mau xanh la cay mau xanh la cay", "circle green", "green_circle circle green hinh tron hinh tron mau "),
    em!("💚", "green_heart", 2, "màu lục trái tim màu lục mau luc trai tim mau luc", "143 emotion green", "green_heart 143 emotion green mau luc trai tim mau"),
    em!("🥗", "green_salad", 6, "salad salad rau xanh thức ăn xanh salad salad rau xanh thuc an", "food green salad", "green_salad food green salad salad salad rau xanh "),
    em!("🩶", "grey_heart", 7, "143 bạc cảm xúc đặc biệt trái tim trái tim màu xám xám xám đen yêu 143 bac cam xuc", "143 emotion gray", "grey_heart 143 emotion gray 143 bac cam xuc dac bi"),
    em!("😺", "grinning_cat", 1, "con mèo khuôn mặt mặt mèo cười miệng há mặt mèo cười tươi miệng mở ra nụ cười con meo khuon mat mat meo cuoi mieng ha", "animal cat face", "grinning_cat animal cat face con meo khuon mat mat"),
    em!("😸", "grinning_cat_with_smiling_eyes", 1, "cười cười toét mắt mặt mặt mèo cười toét mắt cười mặt mèo cười tươi với hai mắt híp lại mèo cuoi cuoi toet mat", "animal cat eye", "grinning_cat_with_smiling_eyes animal cat eye cuoi"),
    em!("😅", "grinning_face_with_sweat", 1, "căng thẳng chán nản cười nhe răng hào hứng lạnh lo lắng mặt miệng mỉm cười mở mồ hôi cang thang chan nan cuoi nhe rang", "cold dejected excited", "grinning_face_with_sweat cold dejected excited can"),
    em!("😆", "grinning_squinting_face", 1, "cười cười ngặt nghẽo cười ngoác miệng cười như được mùa cười to hài lòng mặt mặt cười miệng há mắt nhắm chặt miệng cuoi cuoi ngat ngheo cuoi ngoac mieng", "closed eyes face", "grinning_squinting_face closed eyes face cuoi cuoi"),
    em!("🫹", "grip", 7, "cầm chỉ đó này trái trung lập cam chi do", "grip left neutral", "grip grip left neutral cam chi do nay trai trung l"),
    em!("⛱", "ground", 1, "cái ô trên mặt đất chiếc ô mặt trời mưa nắng cai o tren mat dat chiec o mat troi", "ground rain sun", "ground ground rain sun cai o tren mat dat chiec o "),
    em!("💗", "growing_heart", 2, "bị kích thích lo lắng nhịp tim phát triển trái tim lớn dần bi kich thich lo lang nhip tim", "143 emotion excited", "growing_heart 143 emotion excited bi kich thich lo"),
    em!("🦮", "guide_dog", 6, "chó dẫn đường dẫn đường hỗ trợ hỗ trợ tiếp cận khiếm thị mù cho dan duong dan duong ho tro", "accessibility animal blind", "guide_dog accessibility animal blind cho dan duong"),
    em!("🎸", "guitar", 5, "đàn ghi-ta nhạc nhạc cụ dan ghi-ta nhac nhac cu", "guitar instrument music", "guitar guitar instrument music dan ghi-ta nhac nha"),
    em!("🔫", "gun", 3, "dụng cụ súng súng gắn súng lục súng lục ổ quay súng nước vũ khí dung cu sung sung gan", "gun handgun pistol", "gun gun handgun pistol dung cu sung sung gan sung "),
    em!("🕋", "hajj", 3, "hồi giáo kaaba thuộc hồi giáo tôn giáo hoi giao kaaba thuoc hoi giao", "hajj islam kaaba", "hajj hajj islam kaaba hoi giao kaaba thuoc hoi gia"),
    em!("🔨", "hammer", 3, "búa dụng cụ sửa chữa bua dung cu sua chua", "hammer home improvement", "hammer hammer home improvement bua dung cu sua chu"),
    em!("⚒", "hammer_and_pick", 1, "búa búa chim búa và búa chim dụng cụ bua bua chim bua va bua chim", "hammer pick tool", "hammer_and_pick hammer pick tool bua bua chim bua "),
    em!("🛠", "hammer_and_wrench", 7, "búa búa và cờ lê chìa vặn cờ lê dụng cụ bua bua va co le chia van", "hammer spanner tool", "hammer_and_wrench hammer spanner tool bua bua va c"),
    em!("🐹", "hamster", 7, "chuột hamster mặt mặt hamster thú cưng chuot hamster mat mat hamster", "animal face hamster", "hamster animal face hamster chuot hamster mat mat "),
    em!("👐", "hand", 2, "hai bàn tay đang xòe mở ra tay hai ban tay dang xoe mo ra tay", "hand hands hug", "hand hand hands hug hai ban tay dang xoe mo ra tay"),
    em!("👜", "handbag", 2, "mua sắm quần áo túi túi xách ví mua sam quan ao tui", "bag clothes clothing", "handbag bag clothes clothing mua sam quan ao tui t"),
    em!("🪂", "hangglide", 7, "dù dù kéo lượn nhảy dù du du keo luon", "hang-glide parachute parasail", "hangglide hang-glide parachute parasail du du keo "),
    em!("🐣", "hatching_chick", 7, "ấp gà gà con gà mới nở ap ga ga con", "animal baby bird", "hatching_chick animal baby bird ap ga ga con ga mo"),
    em!("☮", "healing", 1, "biểu tượng hòa bình hòa bình bieu tuong hoa binh hoa binh", "healing peace peaceful", "healing healing peace peaceful bieu tuong hoa binh"),
    em!("🙉", "hear_no_evil_monkey", 1, "cấm điều xấu khỉ khỉ không nghe điều xấu mặt nghe cam dieu xau khi", "animal ears evil", "hear_no_evil_monkey animal ears evil cam dieu xau "),
    em!("❤️", "heart", 7, "cảm xúc tình yêu trái tim trái tim màu đỏ cam xuc tinh yeu trai tim love", "emotion heart love", "heart emotion heart love cam xuc tinh yeu trai tim"),
    em!("❣", "heart_exclamation", 7, "cảm thán chấm câu dấu dấu chấm than hình trái tim đậm cam than cham cau dau", "bang exclamation heart", "heart_exclamation bang exclamation heart cam than "),
    em!("😍", "heart_eyes", 1, "cười lãng mạn mắt mặt mặt cười mắt hình trái tim yêu cuoi lang man mat", "143 bae eye", "heart_eyes 143 bae eye cuoi lang man mat mat mat c"),
    em!("🫶", "heart_hands", 7, "hai bàn tay tạo hình trái tim yêu hai ban tay tao hinh trai tim yeu", "&lt;3 hands heart", "heart_hands &lt;3 hands heart hai ban tay tao hinh"),
    em!("♥", "heart_suit", 1, "bài bộ bài cơ bộ cơ trò chơi bai bo bai co bo co", "card emotion game", "heart_suit card emotion game bai bo bai co bo co t"),
    em!("💘", "heart_with_arrow", 2, "mũi tên thần tình yêu trái tim với mũi tên mui ten than tinh yeu trai tim voi mui ten", "143 adorbs arrow", "heart_with_arrow 143 adorbs arrow mui ten than tin"),
    em!("💝", "heart_with_ribbon", 2, "lễ tình yêu ruy băng trái tim trái tim với ruy băng le tinh yeu ruy bang trai tim", "143 anniversary emotion", "heart_with_ribbon 143 anniversary emotion le tinh "),
    em!("➖", "heavy", 7, "- − dấu toán trừ - − dau", "- − heavy", "heavy - − heavy - − dau toan tru - − dau"),
    em!("🦔", "hedgehog", 6, "có gai nhím co gai nhim", "animal hedgehog spiny", "hedgehog animal hedgehog spiny co gai nhim co gai "),
    em!("🌿", "herb", 4, "lá cây thảo mộc la cay thao moc", "herb leaf plant", "herb herb leaf plant la cay thao moc la cay thao m"),
    em!("🔊", "high", 3, "âm lượng loa cao lớn am luong loa cao lon", "high loud music", "high high loud music am luong loa cao lon am luong"),
    em!("👠", "high_heeled_shoe", 2, "giày giày cao gót gót chân phụ nữ quần áo giay giay cao got got chan", "clothes clothing dress", "high_heeled_shoe clothes clothing dress giay giay "),
    em!("🚄", "highspeed", 7, "đường sắt tàu cao tốc tàu cao tốc nhật bản tàu hỏa tốc độ duong sat tau cao toc tau cao toc nhat ban", "high-speed railway shinkansen", "highspeed high-speed railway shinkansen duong sat "),
    em!("🛣", "highway", 7, "đường đường cao tốc duong duong cao toc", "highway motorway road", "highway highway motorway road duong duong cao toc "),
    em!("🕉", "hindu", 3, "hindu om tôn giáo hindu om ton giao", "hindu om religion", "hindu hindu om religion hindu om ton giao hindu om"),
    em!("🛕", "hindu_temple", 7, "đền hin đu hin-đu hindu den hin du hin-du", "hindu temple", "hindu_temple hindu temple den hin du hin-du hindu "),
    em!("🦛", "hippopotamus", 6, "động vật hà mã dong vat ha ma", "animal hippo hippopotamus", "hippopotamus animal hippo hippopotamus dong vat ha"),
    em!("🕳", "hole", 3, "lỗ lo", "hole", "hole hole lo lo"),
    em!("◅", "hollow", 7, "con trỏ rỗng hướng sang trái con tro rong huong sang trai", "hollow left-pointing pointer", "hollow hollow left-pointing pointer con tro rong h"),
    em!("◦", "hollow_bullet", 7, "dấu đầu dòng rỗng dau dau dong rong", "bullet hollow", "hollow_bullet bullet hollow dau dau dong rong dau "),
    em!("○", "hollow_circle", 7, "chấm rỗng hình tròn vòng tròn cham rong hinh tron vong tron", "circle hollow ring", "hollow_circle circle hollow ring cham rong hinh tr"),
    em!("◷", "hollow_circle_with_upper_right", 7, "hình tròn rỗng với góc phần tư phía trên bên phải hinh tron rong voi goc phan tu phia tren ben phai", "circle hollow quadrant", "hollow_circle_with_upper_right circle hollow quadr"),
    em!("◇", "hollow_diamond", 7, "hình kim cương rỗng hinh kim cuong rong", "diamond hollow", "hollow_diamond diamond hollow hinh kim cuong rong "),
    em!("▿", "hollow_down_pointing_small", 7, "hình tam giác nhỏ rỗng hướng xuống hinh tam giac nho rong huong xuong", "down-pointing hollow small", "hollow_down_pointing_small down-pointing hollow sm"),
    em!("▽", "hollow_down_pointing_triangle", 7, "hình tam giác rỗng hướng xuống hinh tam giac rong huong xuong", "down-pointing hollow triangle", "hollow_down_pointing_triangle down-pointing hollow"),
    em!("◃", "hollow_left_pointing_small", 7, "hình tam giác nhỏ rỗng hướng sang trái hinh tam giac nho rong huong sang trai", "hollow left-pointing small", "hollow_left_pointing_small hollow left-pointing sm"),
    em!("◁", "hollow_left_pointing_triangle", 7, "hình tam giác rỗng hướng sang trái hinh tam giac rong huong sang trai", "hollow left-pointing triangle", "hollow_left_pointing_triangle hollow left-pointing"),
    em!("▭", "hollow_rectangle", 7, "hình chữ nhật rỗng hinh chu nhat rong", "hollow rectangle", "hollow_rectangle hollow rectangle hinh chu nhat ro"),
    em!("⭕", "hollow_red_circle", 3, "o vòng tròn vòng tròn lớn đậm o vong tron vong tron lon dam", "circle heavy hollow", "hollow_red_circle circle heavy hollow o vong tron "),
    em!("▻", "hollow_right_pointing_pointer", 7, "con trỏ rỗng hướng sang phải con tro rong huong sang phai", "hollow pointer right-pointing", "hollow_right_pointing_pointer hollow pointer right"),
    em!("▹", "hollow_right_pointing_small", 7, "hình tam giác nhỏ rỗng hướng sang phải hinh tam giac nho rong huong sang phai", "hollow right-pointing small", "hollow_right_pointing_small hollow right-pointing "),
    em!("▷", "hollow_right_pointing_triangle", 7, "hình tam giác rỗng hướng sang phải hinh tam giac rong huong sang phai", "hollow right-pointing triangle", "hollow_right_pointing_triangle hollow right-pointi"),
    em!("◳", "hollow_square_upper_right", 7, "hình vuông rỗng góc phần tư phía trên bên phải hinh vuong rong goc phan tu phia tren ben phai", "hollow quadrant right", "hollow_square_upper_right hollow quadrant right hi"),
    em!("▵", "hollow_up_pointing_small", 7, "hình tam giác nhỏ rỗng hướng lên hinh tam giac nho rong huong len", "hollow small triangle", "hollow_up_pointing_small hollow small triangle hin"),
    em!("△", "hollow_up_pointing_triangle", 7, "hình tam giác rỗng hướng lên hinh tam giac rong huong len", "hollow triangle up-pointing", "hollow_up_pointing_triangle hollow triangle up-poi"),
    em!("🛖", "home", 7, "lều tròn nhà nhà tròn túp lều leu tron nha nha tron", "home house hut", "home home house hut leu tron nha nha tron tup leu "),
    em!("🐝", "honeybee", 7, "con ong côn trùng động vật mùa xuân ong mật con ong con trung dong vat", "animal bee bumblebee", "honeybee animal bee bumblebee con ong con trung do"),
    em!("🪝", "hook", 7, "bắt bẫy cái móc điểm bán hàng đường cong móc bat bay cai moc", "catch crook curve", "hook catch crook curve bat bay cai moc diem ban ha"),
    em!("🚥", "horizontal", 7, "biển báo đèn đèn giao thông ngang giao thông bien bao den den giao thong ngang", "horizontal intersection light", "horizontal horizontal intersection light bien bao "),
    em!("📯", "horn", 2, "bưu chính bưu điện kèn kèn bưu chính buu chinh buu dien ken", "horn post postal", "horn horn post postal buu chinh buu dien ken ken b"),
    em!("♌", "horoscope", 1, "cung hoàng đạo lá số tử vi sư tử sư tử cung hoang dao la so tu vi su tu", "horoscope leo lion", "horoscope horoscope leo lion cung hoang dao la so "),
    em!("♏", "horoscope2", 1, "bọ cạp bọ cạp cung bọ cạp cung hoàng đạo lá số tử vi thiên yết bo cap bo cap cung bo cap", "horoscope scorpio scorpion", "horoscope2 horoscope scorpio scorpion bo cap bo ca"),
    em!("🐎", "horse", 7, "cưỡi ngựa đua ngựa cuoi ngua dua ngua", "animal equestrian farm", "horse animal equestrian farm cuoi ngua dua ngua cu"),
    em!("🐴", "horse_face", 7, "mặt ngựa mat ngua", "animal dressage equine", "horse_face animal dressage equine mat ngua mat ngu"),
    em!("🏇", "horse_racing", 5, "cuộc đua đua ngựa ngựa ngựa đua người cưỡi ngựa đua cuoc dua dua ngua ngua", "horse jockey racehorse", "horse_racing horse jockey racehorse cuoc dua dua n"),
    em!("🏥", "hospital", 5, "bác sĩ bệnh viện thuốc bac si benh vien thuoc", "building doctor hospital", "hospital building doctor hospital bac si benh vien"),
    em!("♨", "hot", 1, "hơi nước nóng suối suối nước nóng hoi nuoc nong suoi", "hot hotsprings springs", "hot hot hotsprings springs hoi nuoc nong suoi suoi"),
    em!("🌭", "hot_dog", 4, "bánh mì xúc xích xúc xích banh mi xuc xich xuc xich", "dog frankfurter hot", "hot_dog dog frankfurter hot banh mi xuc xich xuc x"),
    em!("🌶", "hot_pepper", 4, "nóng ớt quả ớt nong ot qua ot", "hot pepper", "hot_pepper hot pepper nong ot qua ot nong ot qua o"),
    em!("🏨", "hotel", 5, "khách sạn tòa nhà khach san toa nha", "building hotel", "hotel building hotel khach san toa nha khach san t"),
    em!("⌛", "hourglass_done", 7, "bộ định thời cát đồng hồ cát đồng hồ cát đã chảy hết đồng hồ hẹn giờ bo dinh thoi cat dong ho cat", "done hourglass sand", "hourglass_done done hourglass sand bo dinh thoi ca"),
    em!("🏠", "house", 5, "ngôi nhà nhà ngoi nha nha", "building country heart", "house building country heart ngoi nha nha ngoi nha"),
    em!("🏡", "house_with_garden", 5, "ngôi nhà nhà nhà có vườn vườn ngoi nha nha nha co vuon", "building country garden", "house_with_garden building country garden ngoi nha"),
    em!("🏘", "houses", 5, "những ngôi nhà nhung ngoi nha", "house houses", "houses house houses nhung ngoi nha nhung ngoi nha"),
    em!("😯", "hushed_face", 1, "choáng váng làm thinh mặt mặt làm thinh ngạc nhiên choang vang lam thinh mat", "epic face hushed", "hushed_face epic face hushed choang vang lam thinh"),
    em!("🧊", "ice", 6, "băng đá lạnh viên đá bang da lanh", "cold cube ice", "ice cold cube ice bang da lanh vien da bang da lan"),
    em!("🍨", "ice_cream", 5, "kem món tráng miệng ngọt kem mon trang mieng ngot", "cream dessert food", "ice_cream cream dessert food kem mon trang mieng n"),
    em!("⛸", "ice_skate", 1, "băng giày trượt băng bang giay truot bang", "ice skate skating", "ice_skate ice skate skating bang giay truot bang b"),
    em!("🆔", "id_button", 7, "danh tính id nút id danh tinh id nut id", "button id identity", "id_button button id identity danh tinh id nut id d"),
    em!("🪪", "identification_card", 7, "bảo mật căn cước công dân cccd chứng minh nhân dân cmnd giấy phép thẻ nhận dạng bao mat can cuoc cong dan cccd", "card credentials document", "identification_card card credentials document bao "),
    em!("📥", "inbox_tray", 2, "hộp hộp thư đến khay khay thư đến nhận thư hop hop thu den khay", "box email inbox", "inbox_tray box email inbox hop hop thu den khay kh"),
    em!("🫵", "index_pointing_at_the_viewer", 7, "bạn ngón trỏ chỉ vào người xem trỏ ban ngon tro chi vao nguoi xem tro", "at finger hand", "index_pointing_at_the_viewer at finger hand ban ng"),
    em!("☝", "index_pointing_up", 1, "chỉ lên ngón tay ngón trỏ ngón trỏ chỉ lên trên tay chi len ngon tay", "finger hand index", "index_pointing_up finger hand index chi len ngon t"),
    em!("🔏", "ink", 3, "bút khóa khóa với bút mực ngòi bút riêng tư but khoa khoa voi but", "ink lock locked", "ink ink lock locked but khoa khoa voi but muc ngoi"),
    em!("🔢", "input", 3, "1234 nhập số 1234 nhap so", "1234 input numbers", "input 1234 input numbers 1234 nhap so 1234 nhap so"),
    em!("🔡", "input_latin_lowercase", 3, "abcd chữ chữ thường la tinh nhập nhập chữ thường la tinh abcd chu chu thuong", "abcd input latin", "input_latin_lowercase abcd input latin abcd chu ch"),
    em!("🎹", "instrument", 5, "bàn phím đàn piano nhạc nhạc cụ phím đàn ban phim dan piano nhac", "instrument keyboard music", "instrument instrument keyboard music ban phim dan "),
    em!("◘", "inverse_bullet", 7, "dấu đầu dòng ngược dau dau dong nguoc", "bullet inverse", "inverse_bullet bullet inverse dau dau dong nguoc d"),
    em!("☘", "irish", 1, "ai-len cỏ ba lá thực vật ai-len co ba la thuc vat", "irish plant shamrock", "irish irish plant shamrock ai-len co ba la thuc va"),
    em!("🕌", "islam", 3, "hồi giáo nhà thờ hồi giáo thuộc hồi giáo tôn giáo hoi giao nha tho hoi giao thuoc hoi giao", "islam masjid mosque", "islam islam masjid mosque hoi giao nha tho hoi gia"),
    em!("🎃", "jack_o_lantern", 5, "đèn lồng đèn lồng bí ngô halloween lễ hội lồng lồng đèn bí ngô den long den long bi ngo halloween", "celebration halloween jack", "jack_o_lantern celebration halloween jack den long"),
    em!("🗾", "japan", 3, "bản đồ bản đồ nhật bản nhật bản ban do ban do nhat ban nhat ban", "japan map", "japan japan map ban do ban do nhat ban nhat ban ba"),
    em!("🏯", "japanese_castle", 5, "kiểu nhật lâu đài lâu đài nhật bản kieu nhat lau dai lau dai nhat ban", "building castle japanese", "japanese_castle building castle japanese kieu nhat"),
    em!("㊗", "japanese_congratulations_button", 7, "“chúc mừng” &quot;chúc mừng&quot; bằng tiếng nhật chữ tượng hình nút tiếng nhật “chúc mừng” tiếng nhật “chuc mung” &quot;chuc mung&quot; bang tieng nhat chu tuong hinh", "button congratulations ideograph", "japanese_congratulations_button button congratulat"),
    em!("🈹", "japanese_discount_button", 7, "“giảm giá” chữ tượng hình nút tiếng nhật “giảm giá” tiếng nhật “giam gia” chu tuong hinh nut tieng nhat “giam gia”", "button discount ideograph", "japanese_discount_button button discount ideograph"),
    em!("🎎", "japanese_dolls", 5, "búp bê búp bê nhật bản kiểu nhật bản lễ hội lễ kỷ niệm bup be bup be nhat ban kieu nhat ban", "celebration doll dolls", "japanese_dolls celebration doll dolls bup be bup b"),
    em!("🈚", "japanese_free_of_charge_button", 7, "“miễn phí” chữ tượng hình nút tiếng nhật “miễn phí” tiếng nhật “mien phi” chu tuong hinh nut tieng nhat “mien phi”", "button charge free", "japanese_free_of_charge_button button charge free "),
    em!("🈁", "japanese_here_button", 7, "“tại đây” katakana nút tiếng nhật “tại đây” tiếng nhật “tai day” katakana nut tieng nhat “tai day”", "button here japanese", "japanese_here_button button here japanese “tai d"),
    em!("🈷", "japanese_monthly_amount_button", 7, "“số tiền hàng tháng” chữ tượng hình nút tiếng nhật “số tiền hàng tháng” tiếng nhật “so tien hang thang” chu tuong hinh nut tieng nhat “so tien hang thang”", "amount button ideograph", "japanese_monthly_amount_button amount button ideog"),
    em!("🈵", "japanese_no_vacancy_button", 7, "“hết phòng” chữ tượng hình nút &quot;hết phòng&quot; bằng tiếng nhật nút tiếng nhật “hết phòng” tiếng nhật “het phong” chu tuong hinh nut &quot;het phong&quot; bang tieng nhat", "button ideograph japanese", "japanese_no_vacancy_button button ideograph japane"),
    em!("🈶", "japanese_not_free_of_charge", 7, "“không miễn phí” chữ tượng hình nút tiếng nhật “không miễn phí” tiếng nhật “khong mien phi” chu tuong hinh nut tieng nhat “khong mien phi”", "button charge free", "japanese_not_free_of_charge button charge free “"),
    em!("🈴", "japanese_passing_grade_button", 7, "“vượt cấp” chữ tượng hình nút tiếng nhật “vượt cấp” tiếng nhật “vuot cap” chu tuong hinh nut tieng nhat “vuot cap”", "button grade ideograph", "japanese_passing_grade_button button grade ideogra"),
    em!("🏣", "japanese_post_office", 5, "bưu điện bưu điện nhật bản kiểu nhật buu dien buu dien nhat ban kieu nhat", "building japanese office", "japanese_post_office building japanese office buu "),
    em!("🈲", "japanese_prohibited_button", 7, "“bị cấm” chữ tượng hình nút tiếng nhật “bị cấm” tiếng nhật “bi cam” chu tuong hinh nut tieng nhat “bi cam”", "button ideograph japanese", "japanese_prohibited_button button ideograph japane"),
    em!("🈯", "japanese_reserved_button", 7, "“đặt trước” chữ tượng hình nút tiếng nhật “đặt trước” tiếng nhật “dat truoc” chu tuong hinh nut tieng nhat “dat truoc”", "button ideograph japanese", "japanese_reserved_button button ideograph japanese"),
    em!("㊙", "japanese_secret_button", 7, "“bí mật” chữ tượng hình nút &quot;bí mật&quot; tiếng nhật nút tiếng nhật “bí mật” tiếng nhật “bi mat” chu tuong hinh nut &quot;bi mat&quot; tieng nhat", "button ideograph japanese", "japanese_secret_button button ideograph japanese "),
    em!("🈂", "japanese_service_charge_button", 7, "“phí dịch vụ” katakana nút tiếng nhật “phí dịch vụ” tiếng nhật “phi dich vu” katakana nut tieng nhat “phi dich vu”", "button charge japanese", "japanese_service_charge_button button charge japan"),
    em!("🈳", "japanese_vacancy_button", 7, "“còn trống” chữ tượng hình nút tiếng nhật “còn trống” tiếng nhật “con trong” chu tuong hinh nut tieng nhat “con trong”", "button ideograph japanese", "japanese_vacancy_button button ideograph japanese "),
    em!("👖", "jeans", 2, "quần quần áo quần bò quần dài quan quan ao quan bo", "blue casual clothes", "jeans blue casual clothes quan quan ao quan bo qua"),
    em!("🪼", "jellyfish", 7, "biển bỏng chích động vật không xương sống ối sinh vật biển sinh vật phù du sứa thủy sinh xúc tu bien bong chich", "animal aquarium burn", "jellyfish animal aquarium burn bien bong chich don"),
    em!("🕍", "jew", 3, "đền do thái giáo đường do thái người do thái tôn giáo den do thai giao duong do thai", "jew jewish judaism", "jew jew jewish judaism den do thai giao duong do t"),
    em!("🃏", "joker", 7, "lá bài quân phăng teo trò chơi la bai quan phang teo tro choi", "card game joker", "joker card game joker la bai quan phang teo tro ch"),
    em!("😂", "joy", 1, "cười cười chảy nước mắt hài thật mặt mặt cười với nước mắt vui sướng nước mắt vui đấy vui sướng cuoi cuoi chay nuoc mat hai that haha lol", "crying face feels", "joy crying face feels cuoi cuoi chay nuoc mat hai "),
    em!("🕹", "joystick", 3, "cần điều khiển trò chơi trò chơi điện tử can dieu khien tro choi tro choi dien tu", "game joystick video", "joystick game joystick video can dieu khien tro ch"),
    em!("🦘", "kangaroo", 6, "australia chuột túi chuột túi con nhảy thú có túi australia chuot tui chuot tui con", "animal joey jump", "kangaroo animal joey jump australia chuot tui chuo"),
    em!("🎤", "karaoke", 5, "âm thanh hát karaoke micrô nhạc am thanh hat karaoke", "karaoke mic microphone", "karaoke karaoke mic microphone am thanh hat karaok"),
    em!("🔑", "key", 3, "chìa khóa khóa mật khẩu chia khoa khoa mat khau", "key keys lock", "key key keys lock chia khoa khoa mat khau chia kho"),
    em!("⌨", "keyboard", 7, "bàn phím máy tính ban phim may tinh", "computer keyboard", "keyboard computer keyboard ban phim may tinh ban p"),
    em!("🛴", "kick", 7, "đẩy xe hẩy day xe hay", "kick scooter", "kick kick scooter day xe hay day xe hay"),
    em!("💏", "kiss", 2, "cặp đôi hẹn hò nụ hôn yêu cap doi hen ho nu hon", "anniversary babe bae", "kiss anniversary babe bae cap doi hen ho nu hon ye"),
    em!("😽", "kissing_cat", 1, "con mèo hôn khuôn mặt mắt mặt mèo hôn mắt nhắm con meo hon khuon mat", "animal cat closed", "kissing_cat animal cat closed con meo hon khuon ma"),
    em!("🪁", "kite", 7, "bay bay lên bay lượn diều bay bay len bay luon", "fly kite soar", "kite fly kite soar bay bay len bay luon dieu bay b"),
    em!("🧎", "kneel", 6, "đang quỳ người quỳ quỳ quỳ gối dang quy nguoi quy quy", "kneel kneeling knees", "kneel kneel kneeling knees dang quy nguoi quy quy "),
    em!("🐨", "koala", 7, "con gấu động vật gấu túi koala úc con gau dong vat gau tui", "animal australia bear", "koala animal australia bear con gau dong vat gau t"),
    em!("🥼", "lab_coat", 6, "áo phòng thí nghiệm bác sĩ nhà khoa học thí nghiệm ao phong thi nghiem bac si nha khoa hoc", "clothes coat doctor", "lab_coat clothes coat doctor ao phong thi nghiem b"),
    em!("🏷", "label", 5, "nhãn nhan", "label tag", "label label tag nhan nhan"),
    em!("🥍", "lacrosse", 6, "bóng bóng vợt gậy gôn thể thao bong bong vot gay", "ball goal lacrosse", "lacrosse ball goal lacrosse bong bong vot gay gon "),
    em!("🪜", "ladder", 7, "bậc thang leo trèo nấc thang bac thang leo treo nac", "climb ladder rung", "ladder climb ladder rung bac thang leo treo nac th"),
    em!("🐞", "lady_beetle", 7, "bọ cánh cứng bọ rùa con bọ rùa côn trùng thiên nhiên bo canh cung bo rua con bo rua", "animal beetle garden", "lady_beetle animal beetle garden bo canh cung bo r"),
    em!("💻", "laptop", 2, "cá nhân máy tính máy tính xách tay pc ca nhan may tinh may tinh xach tay", "computer laptop office", "laptop computer laptop office ca nhan may tinh may"),
    em!("🔷", "large_blue_diamond", 3, "hình học hình thoi hình thoi lớn màu lam màu lam hinh hoc hinh thoi hinh thoi lon mau lam", "blue diamond geometric", "large_blue_diamond blue diamond geometric hinh hoc"),
    em!("◯", "large_hollow_circle", 7, "chấm rỗng lớn hình tròn vòng tròn cham rong lon hinh tron vong tron", "circle hollow large", "large_hollow_circle circle hollow large cham rong "),
    em!("🔶", "large_orange_diamond", 3, "hình học hình thoi hình thoi lớn màu cam màu cam hinh hoc hinh thoi hinh thoi lon mau cam", "diamond geometric large", "large_orange_diamond diamond geometric large hinh "),
    em!("🌗", "last", 4, "mặt trăng phần tư trăng hạ huyền mat trang phan tu trang ha huyen", "last moon quarter", "last last moon quarter mat trang phan tu trang ha "),
    em!("⏮", "last_track_button", 7, "bài trước cảnh trước mũi tên nút bài cuối cùng nút bài trước tam giác bai truoc canh truoc mui ten", "arrow button last", "last_track_button arrow button last bai truoc canh"),
    em!("🦥", "lazy", 6, "chậm con lười đủng đỉnh lười cham con luoi dung dinh", "lazy sloth slow", "lazy lazy sloth slow cham con luoi dung dinh luoi "),
    em!("🍃", "leaf_fluttering_in_wind", 5, "gió lá cây lá rung rinh trong gió rung thổi gio la cay la rung rinh trong gio", "blow flutter fluttering", "leaf_fluttering_in_wind blow flutter fluttering gi"),
    em!("📒", "ledger", 2, "sổ cái sổ ghi chép so cai so ghi chep", "ledger notebook", "ledger ledger notebook so cai so ghi chep so cai s"),
    em!("⬅", "left_arrow", 3, "chiều hướng chính hướng tây mũi tên mũi tên trái tây chieu huong chinh huong tay", "arrow cardinal direction", "left_arrow arrow cardinal direction chieu huong ch"),
    em!("↪", "left_arrow_curving_right", 3, "mũi tên mũi tên trái cong sang phải mui ten mui ten trai cong sang phai", "arrow curving left", "left_arrow_curving_right arrow curving left mui te"),
    em!("◖", "left_half_filled_circle", 7, "nửa hình tròn bên trái đặc nua hinh tron ben trai dac", "circle filled half", "left_half_filled_circle circle filled half nua hin"),
    em!("↔", "left_right_arrow", 3, "mũi tên mũi tên hai chiều mũi tên hai hướng mũi tên trái phải mui ten mui ten hai chieu mui ten hai huong", "arrow left-right", "left_right_arrow arrow left-right mui ten mui ten "),
    em!("🗨", "left_speech_bubble", 3, "bài diễn văn bong bóng lời nói trái thoại bai dien van bong bong loi noi trai thoai", "balloon bubble dialog", "left_speech_bubble balloon bubble dialog bai dien "),
    em!("↤", "leftwards_arrow_from_bar", 3, "mũi tên trái từ thanh mui ten trai tu thanh", "arrow bar from", "leftwards_arrow_from_bar arrow bar from mui ten tr"),
    em!("↚", "leftwards_arrow_stroke", 3, "mũi tên trái có dấu gạch chéo mui ten trai co dau gach cheo", "arrow leftwards stroke", "leftwards_arrow_stroke arrow leftwards stroke mui "),
    em!("↢", "leftwards_arrow_tail", 3, "mũi tên trái có đuôi mui ten trai co duoi", "arrow leftwards tail", "leftwards_arrow_tail arrow leftwards tail mui ten "),
    em!("🫲", "leftwards_hand", 7, "bàn tay bàn tay hướng sang bên trái bên trái sang trái ban tay ban tay huong sang ben trai ben trai", "hand handshake hold", "leftwards_hand hand handshake hold ban tay ban tay"),
    em!("↞", "leftwards_two_headed_arrow", 3, "mũi tên trái hai đầu mui ten trai hai dau", "arrow headed leftwards", "leftwards_two_headed_arrow arrow headed leftwards "),
    em!("↜", "leftwards_wave_arrow", 3, "mũi tên sóng trái mui ten song trai", "arrow leftwards wave", "leftwards_wave_arrow arrow leftwards wave mui ten "),
    em!("🐆", "leopard", 7, "báo hoa mai con báo động vật động vật ăn thịt bao hoa mai con bao dong vat", "animal big cat", "leopard animal big cat bao hoa mai con bao dong va"),
    em!("🎚", "level", 5, "mức nhạc thanh trượt thanh trượt mức muc nhac thanh truot", "level music slider", "level level music slider muc nhac thanh truot than"),
    em!("🗽", "liberty", 3, "bức tượng new ny nyc tự do tượng nữ thần tự do buc tuong new ny", "liberty liberty new", "liberty liberty liberty new buc tuong new ny nyc t"),
    em!("🏻", "light", 5, "loại 1–2 màu da màu da sáng loai 1–2 mau da mau da sang", "1–2 light skin", "light 1–2 light skin loai 1–2 mau da mau da sa"),
    em!("🚈", "light_rail", 7, "đường sắt tàu điện nhẹ xe cộ duong sat tau dien nhe xe co", "arrived light monorail", "light_rail arrived light monorail duong sat tau di"),
    em!("🖇", "link", 3, "kẹp giấy kẹp giấy được nối nối kep giay kep giay duoc noi noi", "link linked paperclip", "link link linked paperclip kep giay kep giay duoc "),
    em!("🔗", "link2", 3, "mắt xích mat xich", "link links", "link2 link links mat xich mat xich"),
    em!("🦎", "lizard", 6, "bò sát động vật thằn lằn bo sat dong vat than lan", "animal lizard reptile", "lizard animal lizard reptile bo sat dong vat than "),
    em!("🦞", "lobster", 6, "càng động vật hải sản tôm hùm xúp tôm cua cang dong vat hai san", "animal bisque claws", "lobster animal bisque claws cang dong vat hai san "),
    em!("📍", "location", 2, "đinh ghim đinh ghim hình tròn ghim dinh ghim dinh ghim hinh tron ghim", "location map pin", "location location map pin dinh ghim dinh ghim hinh"),
    em!("🔒", "locked", 3, "đóng khóa riêng tư dong khoa rieng tu", "closed lock locked", "locked closed lock locked dong khoa rieng tu dong "),
    em!("🪵", "log", 7, "gỗ gỗ xẻ khúc gỗ go go xe khuc go", "log lumber timber", "log log lumber timber go go xe khuc go go go xe kh"),
    em!("🍭", "lollipop", 5, "kẹo kẹo mút món tráng miệng ngọt keo keo mut mon trang mieng", "candy dessert food", "lollipop candy dessert food keo keo mut mon trang "),
    em!("🏩", "love_hotel", 5, "khách sạn khách sạn tình yêu tình yêu khach san khach san tinh yeu tinh yeu", "building hotel love", "love_hotel building hotel love khach san khach san"),
    em!("💌", "love_letter", 2, "lá thư thư thư tình trái tim yêu la thu thu thu tinh", "heart letter love", "love_letter heart letter love la thu thu thu tinh "),
    em!("🔈", "low", 3, "âm lượng loa thấp âm thanh nhẹ nhỏ am luong loa thap am thanh nhe", "low soft sound", "low low soft sound am luong loa thap am thanh nhe "),
    em!("🪫", "low_battery", 7, "điện tử năng lượng thấp pin yếu dien tu nang luong thap pin yeu", "battery drained electronic", "low_battery battery drained electronic dien tu nan"),
    em!("◡", "lower_half_circle", 7, "nửa hình tròn dưới nua hinh tron duoi", "circle half lower", "lower_half_circle circle half lower nua hinh tron "),
    em!("◞", "lower_right_quadrant_circular", 7, "cung tròn góc phần tư phía dưới bên phải cung tron goc phan tu phia duoi ben phai", "arc circular lower", "lower_right_quadrant_circular arc circular lower c"),
    em!("◊", "lozenge", 7, "hình quả trám hình thoi kim cương hinh qua tram hinh thoi kim cuong", "diamond lozenge rhombus", "lozenge diamond lozenge rhombus hinh qua tram hinh"),
    em!("🫰", "lt3", 7, "bàn tay với ngón trỏ và ngón cái bắt chéo búng tay đắt tiền tiền bạc tình yêu trái tim ban tay voi ngon tro va ngon cai bat cheo bung tay dat tien", "&lt;3 crossed expensive", "lt3 &lt;3 crossed expensive ban tay voi ngon tro v"),
    em!("🛷", "luge", 7, "đi xe trượt tuyết tuyết xe trượt tuyết di xe truot tuyet tuyet xe truot tuyet", "luge sled sledge", "luge luge sled sledge di xe truot tuyet tuyet xe t"),
    em!("🧳", "luggage", 6, "đóng gói du lịch hành lý vali kéo dong goi du lich hanh ly", "bag luggage packing", "luggage bag luggage packing dong goi du lich hanh "),
    em!("🤥", "lying_face", 6, "mặt mặt nói dối nói dối pinocchio mat mat noi doi noi doi", "face liar lie", "lying_face face liar lie mat mat noi doi noi doi p"),
    em!("✨", "magic", 7, "ánh lấp lánh kỳ diệu lấp lánh ngôi sao anh lap lanh ky dieu lap lanh", "* magic sparkle", "magic * magic sparkle anh lap lanh ky dieu lap lan"),
    em!("🪄", "magic_wand", 7, "gậy thần ma thuật phù thủy thầy phù thủy gay than ma thuat phu thuy", "magic magician wand", "magic_wand magic magician wand gay than ma thuat p"),
    em!("🔎", "magnifying_glass_tilted_right", 3, "dụng cụ kính kính lúp nghiêng sang phải kính phóng đại nghiêng sang phải phóng đại tìm kiếm dung cu kinh kinh lup nghieng sang phai", "contact glass lab", "magnifying_glass_tilted_right contact glass lab du"),
    em!("🀄", "mahjong_red_dragon", 7, "đỏ mạt chược mạt chược rồng đỏ trò chơi do mat chuoc mat chuoc rong do", "dragon game mahjong", "mahjong_red_dragon dragon game mahjong do mat chuo"),
    em!("📮", "mail", 2, "hòm thư hộp thư thư hom thu hop thu thu", "mail mailbox postbox", "mail mail mailbox postbox hom thu hop thu thu hom "),
    em!("🪞", "makeup", 7, "gương gương phản xạ phản ánh phản chiếu phản xạ trang điểm guong guong phan xa phan anh", "makeup mirror reflection", "makeup makeup mirror reflection guong guong phan x"),
    em!("♂", "male", 1, "đàn ông ký hiệu nam dan ong ky hieu nam", "male man sign", "male male man sign dan ong ky hieu nam dan ong ky "),
    em!("🦣", "mammoth", 6, "có lông động vật lớn ngà tuyệt chủng voi ma mút co long dong vat lon", "animal extinction large", "mammoth animal extinction large co long dong vat l"),
    em!("👨", "man", 2, "đàn ông người lớn dan ong nguoi lon", "adult bro man", "man adult bro man dan ong nguoi lon dan ong nguoi "),
    em!("👞", "man_s_shoe", 2, "đàn ông giày giày nam quần áo dan ong giay giay nam", "brown clothes clothing", "man_s_shoe brown clothes clothing dan ong giay gia"),
    em!("🥭", "mango", 6, "nhiệt đới trái cây xoài nhiet doi trai cay xoai", "food fruit mango", "mango food fruit mango nhiet doi trai cay xoai nhi"),
    em!("🕰", "mantelpiece_clock", 3, "đồng hồ đồng hồ để bàn thời gian dong ho dong ho de ban thoi gian", "clock mantelpiece time", "mantelpiece_clock clock mantelpiece time dong ho d"),
    em!("🦽", "manual_wheelchair", 6, "hỗ trợ tiếp cận trợ năng xe lăn tay ho tro tiep can tro nang xe lan tay", "accessibility manual wheelchair", "manual_wheelchair accessibility manual wheelchair "),
    em!("🗺", "map", 3, "bản đồ bản đồ thế giới thế giới ban do ban do the gioi the gioi", "map world", "map map world ban do ban do the gioi the gioi ban "),
    em!("🫍", "marine", 7, "biển cá voi đại dương bien ca voi dai duong", "marine ocean whale", "marine marine ocean whale bien ca voi dai duong bi"),
    em!("❔", "mark", 7, "chấm chấm câu dấu chấm hỏi màu trắng dấu hỏi mờ cham cham cau dau cham hoi mau trang", "? mark outlined", "mark ? mark outlined cham cham cau dau cham hoi ma"),
    em!("🧉", "mate", 6, "đồ uống trà nhựa ruồi do uong tra nhua ruoi", "drink mate", "mate drink mate do uong tra nhua ruoi do uong tra "),
    em!("🍖", "meat_on_bone", 5, "thịt thịt bám xương xương thit thit bam xuong xuong", "bone meat", "meat_on_bone bone meat thit thit bam xuong xuong t"),
    em!("🦾", "mechanical_arm", 6, "cánh tay giả giả hỗ trợ hỗ trợ tiếp cận canh tay gia gia ho tro", "accessibility arm mechanical", "mechanical_arm accessibility arm mechanical canh t"),
    em!("🦿", "mechanical_leg", 6, "chân giả giả hỗ trợ hỗ trợ tiếp cận chan gia gia ho tro", "accessibility leg mechanical", "mechanical_leg accessibility leg mechanical chan g"),
    em!("🏽", "medium", 5, "loại 4 màu da màu da trung bình loai 4 mau da mau da trung binh", "4 medium skin", "medium 4 medium skin loai 4 mau da mau da trung bi"),
    em!("🏾", "mediumdark", 5, "loại 5 màu da màu da tối trung bình loai 5 mau da mau da toi trung binh", "5 medium-dark skin", "mediumdark 5 medium-dark skin loai 5 mau da mau da"),
    em!("🏼", "mediumlight", 5, "loại 3 màu da màu da sáng trung bình loai 3 mau da mau da sang trung binh", "3 medium-light skin", "mediumlight 3 medium-light skin loai 3 mau da mau "),
    em!("📝", "memo", 2, "bút chì sổ ghi nhớ but chi so ghi nho", "communication media memo", "memo communication media memo but chi so ghi nho b"),
    em!("👬", "men_holding_hands", 2, "cặp đôi cặp đôi đồng tính nam cặp song sinh hai người đàn ông nắm tay hai người đàn ông nắm tay nhau hoàng đạo người đàn ông song tử cap doi cap doi dong tinh nam cap song sinh", "bae bestie bff", "men_holding_hands bae bestie bff cap doi cap doi d"),
    em!("🚹", "men_s_room", 7, "nam nhà vệ sinh nhà vệ sinh nam phòng vệ sinh wc nam nha ve sinh nha ve sinh nam", "bathroom lavatory man", "men_s_room bathroom lavatory man nam nha ve sinh n"),
    em!("🧜", "merperson", 6, "chàng tiên cá công chúa cá đinh ba nàng tiên cá người cá sinh vật biển thần thoại truyện cổ tích chang tien ca cong chua ca dinh ba", "creature fairytale folklore", "merperson creature fairytale folklore chang tien c"),
    em!("🪋", "meteor", 7, "đá không gian ngôi sao rơi sao băng tận thế trọng lực da khong gian ngoi sao", "apocalypse falling fireball", "meteor apocalypse falling fireball da khong gian n"),
    em!("🚇", "metro", 7, "di chuyển tàu điện tàu điện ngầm di chuyen tau dien tau dien ngam", "metro subway travel", "metro metro subway travel di chuyen tau dien tau d"),
    em!("🌮", "mexican", 4, "bánh mexico bánh taco banh mexico banh taco", "mexican taco", "mexican mexican taco banh mexico banh taco banh me"),
    em!("🎙", "mic", 5, "micrô micrô phòng thu âm nhạc phòng thu micro micro phong thu am nhac", "mic microphone music", "mic mic microphone music micro micro phong thu am "),
    em!("🖕", "middle_finger", 3, "ngón giữa ngón tay tay ngon giua ngon tay tay", "finger hand middle", "middle_finger finger hand middle ngon giua ngon ta"),
    em!("🌌", "milky", 4, "dải ngân hà vũ trụ dai ngan ha vu tru", "milky space way", "milky milky space way dai ngan ha vu tru dai ngan "),
    em!("🚐", "minibus", 7, "xe buýt xe buýt nhỏ xe cộ xe buyt xe buyt nho xe co", "bus drive minibus", "minibus bus drive minibus xe buyt xe buyt nho xe c"),
    em!("🪩", "mirror_ball", 7, "buổi tiệc disco khiêu vũ long lanh quả cầu gương sàn nhảy buoi tiec disco khieu vu", "ball dance disco", "mirror_ball ball dance disco buoi tiec disco khieu"),
    em!("🗿", "moai", 3, "bức tượng khuôn mặt tượng moai tượng moyai buc tuong khuon mat tuong moai", "face moai moyai", "moai face moai moyai buc tuong khuon mat tuong moa"),
    em!("📱", "mobile_phone", 2, "di động điện thoại điện thoại di động di dong dien thoai dien thoai di dong", "cell communication mobile", "mobile_phone cell communication mobile di dong die"),
    em!("📴", "mobile_phone_off", 2, "di động điện thoại tắt tắt điện thoại di động di dong dien thoai tat", "cell mobile off", "mobile_phone_off cell mobile off di dong dien thoa"),
    em!("📲", "mobile_phone_with_arrow", 2, "di động điện thoại điện thoại di động có mũi tên gọi mũi tên nhận di dong dien thoai dien thoai di dong co mui ten", "arrow build call", "mobile_phone_with_arrow arrow build call di dong d"),
    em!("💰", "money_bag", 2, "đô la tiền túi do la tien tui", "bag bank bet", "money_bag bag bank bet do la tien tui do la tien t"),
    em!("🤑", "money_mouth_face", 6, "mặt mặt có tiền ở miệng miệng tiền mat mat co tien o mieng mieng", "face money money-mouth", "money_mouth_face face money money-mouth mat mat co"),
    em!("💸", "money_with_wings", 2, "bay cánh đô la tiền có cánh tiền giấy bay canh do la", "bank banknote bill", "money_with_wings bank banknote bill bay canh do la"),
    em!("🐒", "monkey", 7, "chuối con khỉ động vật khỉ quả chuối chuoi con khi dong vat", "animal banana monkey", "monkey animal banana monkey chuoi con khi dong vat"),
    em!("🐵", "monkey_face", 7, "động vật khỉ khuôn mặt quả chuối dong vat khi khuon mat", "animal banana face", "monkey_face animal banana face dong vat khi khuon "),
    em!("🚝", "monorail", 7, "đường một ray xe cộ duong mot ray xe co", "monorail vehicle", "monorail monorail vehicle duong mot ray xe co duon"),
    em!("🎑", "moon_viewing_ceremony", 5, "kỷ niệm lễ kỷ niệm lễ ngắm trăng mặt trăng ky niem le ky niem le ngam trang", "celebration ceremony moon", "moon_viewing_ceremony celebration ceremony moon ky"),
    em!("🌄", "morning", 4, "bình minh bình minh trên núi buổi sáng mặt trời núi binh minh binh minh tren nui buoi sang", "morning mountains over", "morning morning mountains over binh minh binh minh"),
    em!("🛵", "motor", 7, "mô tơ xe tay ga mo to xe tay ga", "motor scooter", "motor motor scooter mo to xe tay ga mo to xe tay g"),
    em!("🛥", "motor_boat", 7, "thuyền thuyền máy thuyen thuyen may", "boat motor motorboat", "motor_boat boat motor motorboat thuyen thuyen may "),
    em!("🏍", "motorcycle", 5, "đua xe xe máy dua xe xe may", "motorcycle racing", "motorcycle motorcycle racing dua xe xe may dua xe "),
    em!("🦼", "motorized_wheelchair", 6, "hỗ trợ tiếp cận trợ năng xe lăn tự động ho tro tiep can tro nang xe lan tu dong", "accessibility motorized wheelchair", "motorized_wheelchair accessibility motorized wheel"),
    em!("⛰", "mountain", 1, "núi nui", "mountain", "mountain mountain nui nui"),
    em!("🚞", "mountain_railway", 7, "đường ray leo núi đường sắt núi toa xe duong ray leo nui duong sat nui", "car mountain railway", "mountain_railway car mountain railway duong ray le"),
    em!("🐁", "mouse", 7, "chuột động vật chuot dong vat", "animal animals mouse", "mouse animal animals mouse chuot dong vat chuot do"),
    em!("🐭", "mouse_face", 7, "chuột động vật mặt chuot dong vat mat", "animal face mouse", "mouse_face animal face mouse chuot dong vat mat ch"),
    em!("👄", "mouth", 7, "cơ thể hôn làm đẹp miệng môi co the hon lam dep", "beauty body kiss", "mouth beauty body kiss co the hon lam dep mieng mo"),
    em!("🤶", "mrs_claus", 6, "bà già noel giáng sinh mẹ mẹ giáng sinh ba gia noel giang sinh me", "celebration christmas claus", "mrs_claus celebration christmas claus ba gia noel "),
    em!("🎶", "music", 5, "các nốt nhạc nhạc nốt nhạc cac not nhac nhac not nhac", "music musical note", "music music musical note cac not nhac nhac not nha"),
    em!("🎵", "musical_note", 5, "nhạc nốt nhạc nhac not nhac", "music musical note", "musical_note music musical note nhac not nhac nhac"),
    em!("🎼", "musical_score", 5, "bản nhạc khuông nhạc nhạc ban nhac khuong nhac nhac", "music musical note", "musical_score music musical note ban nhac khuong n"),
    em!("🔇", "mute", 3, "cái loa im lặng không ồn ào tắt loa tắt tiếng cai loa im lang khong on ao", "mute muted quiet", "mute mute muted quiet cai loa im lang khong on ao "),
    em!("💅", "nail_polish", 2, "chăm sóc đánh bóng làm móng tay móng tay mỹ phẩm sơn móng tay cham soc danh bong lam mong tay", "bored care cosmetics", "nail_polish bored care cosmetics cham soc danh bon"),
    em!("🏞", "national", 5, "công viên công viên quốc gia cong vien cong vien quoc gia", "national park", "national national park cong vien cong vien quoc gi"),
    em!("🌊", "nature", 4, "đại dương nước sóng dai duong nuoc song", "nature ocean surf", "nature nature ocean surf dai duong nuoc song dai d"),
    em!("🤢", "nauseated_face", 6, "buồn nôn mặt mặt buồn nôn nôn mửa buon non mat mat buon non", "face gross nasty", "nauseated_face face gross nasty buon non mat mat b"),
    em!("🧿", "nazar_amulet", 6, "bùa bùa may mắn nazar hạt mắt ác mê hoặc nhìn bua bua may man nazar hat", "amulet bead blue", "nazar_amulet amulet bead blue bua bua may man naza"),
    em!("👔", "necktie", 2, "áo sơ mi cà vạt quần áo trang trọng ao so mi ca vat quan ao", "clothing employed necktie", "necktie clothing employed necktie ao so mi ca vat "),
    em!("🧵", "needle", 6, "kim may ổng chỉ sợi chỉ xâu kim may ong chi", "needle sewing spool", "needle needle sewing spool kim may ong chi soi chi"),
    em!("🪺", "nest_with_eggs", 7, "làm tổ tổ có trứng lam to to co trung", "bird branch egg", "nest_with_eggs bird branch egg lam to to co trung "),
    em!("🆕", "new_button", 7, "mới new nút new moi new nut new", "button new", "new_button button new moi new nut new moi new nut "),
    em!("🌑", "new_moon", 4, "bóng tối mặt trăng trăng non bong toi mat trang trang non", "dark moon new", "new_moon dark moon new bong toi mat trang trang no"),
    em!("🌚", "new_moon_face", 4, "mặt mặt trăng mặt trăng non mat mat trang mat trang non", "face moon new", "new_moon_face face moon new mat mat trang mat tran"),
    em!("🗞", "news", 3, "báo báo giấy cuộn tạp chí tờ báo được cuộn tròn bao bao giay cuon", "news newspaper paper", "news news newspaper paper bao bao giay cuon tap ch"),
    em!("📰", "newspaper", 2, "báo tạp chí tin tức bao tap chi tin tuc", "communication news newspaper", "newspaper communication news newspaper bao tap chi"),
    em!("⏭", "next_track_button", 7, "bài tiếp theo cảnh tiếp theo mũi tên nút bài tiếp theo tam giác bai tiep theo canh tiep theo mui ten", "arrow button next", "next_track_button arrow button next bai tiep theo "),
    em!("🆖", "ng_button", 7, "ng nút ng ng nut ng", "button ng", "ng_button button ng ng nut ng ng nut ng"),
    em!("🌃", "night", 4, "đêm đêm có sao sao dem dem co sao sao", "night star stars", "night night star stars dem dem co sao sao dem dem "),
    em!("🕘", "nine_o_clock", 3, "00 9 9:00 chín đồng hồ giờ 00 9 9:00", "9 9:00 clock", "nine_o_clock 9 9:00 clock 00 9 9:00 chin dong ho g"),
    em!("🕤", "nine_thirty", 3, "9 9:30 ba mươi chín chín giờ ba mươi chín giờ ba mươi phút đồng hồ 9 9:30 ba muoi", "30 9 9:30", "nine_thirty 30 9 9:30 9 9:30 ba muoi chin chin gio"),
    em!("🚯", "no_littering", 7, "bị cấm bị nghiêm cấm cấm xả rác không xả rác bi cam bi nghiem cam cam xa rac", "forbidden litter littering", "no_littering forbidden litter littering bi cam bi "),
    em!("📵", "no_mobile_phones", 2, "cấm cấm điện thoại di động di động điện thoại điện thoại di động không cam cam dien thoai di dong di dong", "cell forbidden mobile", "no_mobile_phones cell forbidden mobile cam cam die"),
    em!("🚷", "no_pedestrians", 7, "cấm cấm người đi bộ không không cho phép không có người đi bộ cam cam nguoi di bo khong", "forbidden no not", "no_pedestrians forbidden no not cam cam nguoi di b"),
    em!("🚭", "no_smoking", 7, "bị cấm bị nghiêm cấm cấm hút thuốc hút thuốc không bi cam bi nghiem cam cam hut thuoc", "forbidden no not", "no_smoking forbidden no not bi cam bi nghiem cam c"),
    em!("👃", "nose", 7, "cơ thể mũi co the mui", "body nose noses", "nose body nose noses co the mui co the mui"),
    em!("🗒", "note", 3, "gáy xoắn ghi chú sổ sổ ghi chú gáy xoắn gay xoan ghi chu so", "note notepad pad", "note note notepad pad gay xoan ghi chu so so ghi c"),
    em!("📓", "notebook", 2, "sổ ghi chép so ghi chep", "notebook", "notebook notebook so ghi chep so ghi chep"),
    em!("📔", "notebook_with_decorative_cover", 2, "bìa sách sổ ghi chép sổ ghi chép có bìa trang trí trang trí bia sach so ghi chep", "book cover decorated", "notebook_with_decorative_cover book cover decorate"),
    em!("🛑", "octagonal", 7, "bát giác dừng ký hiệu ký hiệu dừng bat giac dung ky hieu", "octagonal sign stop", "octagonal octagonal sign stop bat giac dung ky hie"),
    em!("🐙", "octopus", 7, "bạch tuộc đại dương động vật sinh vật bach tuoc dai duong dong vat", "animal creature ocean", "octopus animal creature ocean bach tuoc dai duong "),
    em!("🍢", "oden", 5, "hải sản kẹp món oden que xiên hai san kep mon oden", "food kebab oden", "oden food kebab oden hai san kep mon oden que xien"),
    em!("🏢", "office_building", 5, "công việc dạng lập phương thành phố tòa nhà văn phòng cong viec dang lap phuong thanh pho", "building city cubical", "office_building building city cubical cong viec da"),
    em!("🛢", "oil_drum", 7, "dầu thùng dau thung", "drum oil", "oil_drum drum oil dau thung dau thung"),
    em!("👌", "ok", 7, "bàn tay làm dấu ok chắc chắn rồi được ok ok nha tay tuyệt ban tay lam dau ok chac chan roi duoc", "awesome bet dope", "ok awesome bet dope ban tay lam dau ok chac chan r"),
    em!("🆗", "ok_button", 7, "nút ok ok nut ok ok", "button ok okay", "ok_button button ok okay nut ok ok nut ok ok"),
    em!("📼", "old", 2, "băng vhs video bang vhs video", "old school tape", "old old school tape bang vhs video bang vhs video"),
    em!("🗝", "old_key", 3, "chìa khóa chìa khóa cũ cũ đầu mối khóa chia khoa chia khoa cu cu", "clue key lock", "old_key clue key lock chia khoa chia khoa cu cu da"),
    em!("👵", "old_woman", 2, "cụ bà già người lớn phụ nữ cu ba gia nguoi lon", "adult elderly grandma", "old_woman adult elderly grandma cu ba gia nguoi lo"),
    em!("🧓", "older_person", 6, "già giới tính không xác định giới tính trung lập người lớn tuổi gia gioi tinh khong xac dinh gioi tinh trung lap", "adult elderly grandparent", "older_person adult elderly grandparent gia gioi ti"),
    em!("🫒", "olive", 7, "ôliu thức ăn oliu thuc an", "food olive", "olive food olive oliu thuc an oliu thuc an"),
    em!("🔛", "on_arrow", 3, "dấu mũi tên mũi tên on! on dau mui ten mui ten on!", "arrow mark on!", "on_arrow arrow mark on! dau mui ten mui ten on! on"),
    em!("🚍", "oncoming_bus", 7, "đang tới xe buýt xe buýt đang tới dang toi xe buyt xe buyt dang toi", "bus cars oncoming", "oncoming_bus bus cars oncoming dang toi xe buyt xe"),
    em!("🚔", "oncoming_police_car", 7, "cảnh sát đang tới xe cảnh sát đang tới xe hơi canh sat dang toi xe canh sat dang toi", "car oncoming police", "oncoming_police_car car oncoming police canh sat d"),
    em!("🚖", "oncoming_taxi", 7, "taxi đang tới xe cộ taxi dang toi xe co", "cab cabbie cars", "oncoming_taxi cab cabbie cars taxi dang toi xe co "),
    em!("🕐", "one_o_clock", 3, "00 1 1:00 đồng hồ giờ một 00 1 1:00", "1 1:00 clock", "one_o_clock 1 1:00 clock 00 1 1:00 dong ho gio mot"),
    em!("🩱", "one_piece_swimsuit", 7, "áo tắm một mảnh bộ áo tắm ao tam mot manh bo ao tam", "bathing one-piece suit", "one_piece_swimsuit bathing one-piece suit ao tam m"),
    em!("🕜", "one_thirty", 3, "1 1:30 ba mươi đồng hồ một một giờ ba mươi phút 1 1:30 ba muoi", "1 1:30 30", "one_thirty 1 1:30 30 1 1:30 ba muoi dong ho mot mo"),
    em!("🧅", "onion", 6, "gia vị hành gia vi hanh", "flavoring onion", "onion flavoring onion gia vi hanh gia vi hanh"),
    em!("📖", "open_book", 2, "mở sách sách đang mở mo sach sach dang mo", "book education fantasy", "open_book book education fantasy mo sach sach dang"),
    em!("📂", "open_file_folder", 2, "mở tệp thư mục thư mục tệp mở mo tep thu muc", "file folder open", "open_file_folder file folder open mo tep thu muc t"),
    em!("📭", "open_mailbox_with_lowered_flag", 2, "hòm thư hộp thư hộp thư được mở với lá cờ nằm ngang mở nằm ngang thư hom thu hop thu hop thu duoc mo voi la co nam ngang", "flag lowered mail", "open_mailbox_with_lowered_flag flag lowered mail h"),
    em!("📬", "open_mailbox_with_raised_flag", 2, "hòm thư hộp thư hộp thư được mở với lá cờ đứng mở thư hom thu hop thu hop thu duoc mo voi la co dung", "flag mail mailbox", "open_mailbox_with_raised_flag flag mail mailbox ho"),
    em!("💿", "optical_disk", 2, "cd đĩa máy tính quang cd dia may tinh", "blu-ray cd computer", "optical_disk blu-ray cd computer cd dia may tinh q"),
    em!("🟧", "orange", 7, "da cam hình vuông hình vuông màu cam màu cam ô vuông da cam hinh vuong hinh vuong mau cam", "orange square", "orange orange square da cam hinh vuong hinh vuong "),
    em!("📙", "orange_book", 2, "màu cam sách sách màu cam mau cam sach sach mau cam", "book education fantasy", "orange_book book education fantasy mau cam sach sa"),
    em!("🟠", "orange_circle", 7, "da cam hình tròn hình tròn màu cam màu cam vòng tròn da cam hinh tron hinh tron mau cam", "circle orange", "orange_circle circle orange da cam hinh tron hinh "),
    em!("🧡", "orange_heart", 6, "màu cam trái tim màu cam mau cam trai tim mau cam", "143 heart orange", "orange_heart 143 heart orange mau cam trai tim mau"),
    em!("🦧", "orangutan", 6, "động vật đười ươi vượn người dong vat duoi uoi vuon nguoi", "animal ape monkey", "orangutan animal ape monkey dong vat duoi uoi vuon"),
    em!("🦦", "otter", 6, "bắt cá nghịch ngợm rái cá bat ca nghich ngom rai ca", "animal fishing otter", "otter animal fishing otter bat ca nghich ngom rai "),
    em!("📤", "outbox_tray", 2, "đã gửi hộp hộp thư đi khay khay thư đi thư da gui hop hop thu di", "box email letter", "outbox_tray box email letter da gui hop hop thu di"),
    em!("🦉", "owl", 6, "chim cú động vật khôn ngoan chim cu dong vat", "animal bird ornithology", "owl animal bird ornithology chim cu dong vat khon "),
    em!("🐂", "ox", 7, "bò đực bò mộng cung hoàng đạo cung kim ngưu bo duc bo mong cung hoang dao", "animal animals bull", "ox animal animals bull bo duc bo mong cung hoang d"),
    em!("🦪", "oyster", 6, "hàu lặn ngọc trai hau lan ngoc trai", "diving oyster pearl", "oyster diving oyster pearl hau lan ngoc trai hau l"),
    em!("📦", "package", 2, "bưu kiện gói hộp buu kien goi hop", "box communication delivery", "package box communication delivery buu kien goi ho"),
    em!("📃", "page_with_curl", 2, "quăn tài liệu trang trang bị quăn quan tai lieu trang", "curl document page", "page_with_curl curl document page quan tai lieu tr"),
    em!("📟", "pager", 2, "máy nhắn tin may nhan tin", "communication pager", "pager communication pager may nhan tin may nhan ti"),
    em!("🖌", "paintbrush", 3, "cọ vẽ tranh tranh vẽ co ve tranh tranh ve", "paintbrush painting", "paintbrush paintbrush painting co ve tranh tranh v"),
    em!("🌴", "palm_tree", 4, "cây cây cọ cay cay co", "beach palm plant", "palm_tree beach palm plant cay cay co cay cay co"),
    em!("🥞", "pancakes", 6, "bánh kếp thức ăn banh kep thuc an", "breakfast crepe food", "pancakes breakfast crepe food banh kep thuc an ban"),
    em!("🐼", "panda", 7, "gấu trúc mặt mặt gấu trúc gau truc mat mat gau truc", "animal bamboo face", "panda animal bamboo face gau truc mat mat gau truc"),
    em!("🧻", "paper", 6, "cuộn giấy giấy toilet giấy vệ sinh cuon giay giay toilet giay ve sinh", "paper roll toilet", "paper paper roll toilet cuon giay giay toilet giay"),
    em!("📎", "paperclip", 2, "kẹp giấy kep giay", "paperclip", "paperclip paperclip kep giay kep giay"),
    em!("🦜", "parrot", 6, "chim con vẹt cướp biển nói chuyện vẹt chim con vet cuop bien", "animal bird ornithology", "parrot animal bird ornithology chim con vet cuop b"),
    em!("🎉", "party", 5, "buổi tiệc lễ kỷ niệm pháo bông sinh nhật pháo giấy buổi tiệc buoi tiec le ky niem phao bong sinh nhat tada chucmung", "awesome birthday celebrate", "party awesome birthday celebrate buoi tiec le ky n"),
    em!("🥳", "partying_face", 6, "buổi tiệc hào hứng lễ kỷ niệm mặt tiệc tùng mũ sinh nhật sừng tiệc tùng buoi tiec hao hung le ky niem", "bday birthday celebrate", "partying_face bday birthday celebrate buoi tiec ha"),
    em!("🛳", "passenger", 7, "hành khách tàu chở khách tàu thủy hanh khach tau cho khach tau thuy", "passenger ship", "passenger passenger ship hanh khach tau cho khach "),
    em!("🛂", "passport_control", 7, "hộ chiếu kiểm soát kiểm soát hộ chiếu ho chieu kiem soat kiem soat ho chieu", "control passport", "passport_control control passport ho chieu kiem so"),
    em!("⏸", "pause_button", 7, "dọc kép nút tạm dừng tạm dừng thanh doc kep nut tam dung", "bar button double", "pause_button bar button double doc kep nut tam dun"),
    em!("🦚", "peacock", 6, "chim con công công mái phô trương tự hào chim con cong cong mai", "animal bird colorful", "peacock animal bird colorful chim con cong cong ma"),
    em!("🥜", "peanuts", 6, "đậu phộng quả hạch rau củ thức ăn dau phong qua hach rau cu", "food nut peanut", "peanuts food nut peanut dau phong qua hach rau cu "),
    em!("🍐", "pear", 5, "hoa quả lê hoa qua le", "fruit pear", "pear fruit pear hoa qua le hoa qua le"),
    em!("✏", "pencil", 7, "bút chì văn phòng phẩm but chi van phong pham", "pencil", "pencil pencil but chi van phong pham but chi van p"),
    em!("🐧", "penguin", 7, "chim chim cánh cụt động vật nam cực chim chim canh cut dong vat", "animal antarctica bird", "penguin animal antarctica bird chim chim canh cut "),
    em!("😔", "pensive_face", 1, "mặt mặt trầm ngâm thất vọng trầm ngâm mat mat tram ngam that vong", "awful bored dejected", "pensive_face awful bored dejected mat mat tram nga"),
    em!("🧑", "person", 6, "giới tính chung giới tính không xác định người người lớn gioi tinh chung gioi tinh khong xac dinh nguoi", "adult person", "person adult person gioi tinh chung gioi tinh khon"),
    em!("🚴", "person_biking", 7, "đạp xe người đạp xe người đi xe đạp thể thao vận động viên đua xe đạp xe đạp dap xe nguoi dap xe nguoi di xe dap", "bicycle bicyclist bike", "person_biking bicycle bicyclist bike dap xe nguoi "),
    em!("🤦", "person_facepalming", 6, "hoài nghi không tin nổi lại nữa rồi lòng bàn tay mặt người dùng tay che mặt người lấy tay che mặt tay che mặt tức giận hoai nghi khong tin noi lai nua roi", "again bewilder disbelief", "person_facepalming again bewilder disbelief hoai n"),
    em!("🙍", "person_frowning", 1, "bực tức buồn bã cau mày cử chỉ khó chịu không vui người đang cau mày thất vọng buc tuc buon ba cau may", "annoyed disappointed disgruntled", "person_frowning annoyed disappointed disgruntled b"),
    em!("💆", "person_getting_massage", 2, "đau đầu mặt mát xa người được xoa bóp mặt thẩm mĩ viện thư giãn trị liệu xoa bóp dau dau mat mat xa", "face getting headache", "person_getting_massage face getting headache dau d"),
    em!("🏌", "person_golfing", 5, "bóng golf gạt bóng golf gôn người chơi golf người chơi gôn pga quả bóng sân tập gôn bong golf gat bong golf", "ball birdie caddy", "person_golfing ball birdie caddy bong golf gat bon"),
    em!("🛌", "person_in_bed", 7, "chợp mắt khách sạn mệt mỏi ngủ ngủ ngoan nhé người trên giường say giấc chop mat khach san met moi", "bed bedtime good", "person_in_bed bed bedtime good chop mat khach san "),
    em!("🧘", "person_in_lotus_position", 6, "an lạc bắt chéo chân người ngồi kiết già người ở tư thế hoa sen thanh bình thiền thư giãn yoga yogi an lac bat cheo chan nguoi ngoi kiet gia", "cross legged legs", "person_in_lotus_position cross legged legs an lac "),
    em!("🕴", "person_in_suit_levitating", 3, "bộ đồ đàn ông kinh doanh người đàn ông mặc vest đang bay lên bo do dan ong kinh doanh", "business levitating person", "person_in_suit_levitating business levitating pers"),
    em!("🚵", "person_mountain_biking", 7, "người đạp xe người đi xe đạp người đi xe đạp leo núi núi thể thao vận động viên vận động viên đua xe đạp xe đạp nguoi dap xe nguoi di xe dap nguoi di xe dap leo nui", "bicycle bicyclist bike", "person_mountain_biking bicycle bicyclist bike nguo"),
    em!("🤽", "person_playing_water_polo", 6, "bơi lội bóng người chơi bóng dưới nước người chơi bóng nước nước thể thao dưới nước boi loi bong nguoi choi bong duoi nuoc", "person playing polo", "person_playing_water_polo person playing polo boi "),
    em!("🚣", "person_rowing_boat", 7, "bè câu cá hồ người chèo thuyền sông thuyền thuyền có mái chèo xuồng be cau ca ho", "boat canoe cruise", "person_rowing_boat boat canoe cruise be cau ca ho "),
    em!("🏃", "person_running", 5, "chạy bộ chạy đua maratông chạy nhanh đang đến người chạy tốc độ vội vã chay bo chay dua maratong chay nhanh", "fast hurry marathon", "person_running fast hurry marathon chay bo chay du"),
    em!("🧍", "person_standing", 6, "đang đứng đứng người đứng dang dung dung nguoi dung", "person stand standing", "person_standing person stand standing dang dung du"),
    em!("🏄", "person_surfing", 5, "bãi biển biển lướt sóng người lướt sóng sóng thể thao vận động viên lướt sóng bai bien bien luot song", "beach ocean person", "person_surfing beach ocean person bai bien bien lu"),
    em!("🛀", "person_taking_bath", 7, "bồn tắm người đang tắm bồn tắm bon tam nguoi dang tam bon tam", "bath bathtub person", "person_taking_bath bath bathtub person bon tam ngu"),
    em!("👳", "person_wearing_turban", 2, "khăn turban khăn xếp người đội khăn xếp khan turban khan xep nguoi doi khan xep", "person turban wearing", "person_wearing_turban person turban wearing khan t"),
    em!("🫅", "person_with_crown", 7, "cao quý hoàng gia người đội vương miện quân vương vương giả cao quy hoang gia nguoi doi vuong mien", "crown monarch noble", "person_with_crown crown monarch noble cao quy hoan"),
    em!("👰", "person_with_veil", 2, "cô dâu cô dâu với khăn voan cưới khăn voan mạng che mặt người người đội khăn voan co dau co dau voi khan voan cuoi", "person veil wedding", "person_with_veil person veil wedding co dau co dau"),
    em!("☎", "phone", 1, "điện thoại điện thoại bàn dien thoai dien thoai ban", "phone telephone", "phone phone telephone dien thoai dien thoai ban di"),
    em!("🪅", "pi_ata", 7, "buổi tiệc kẹo kỷ niệm lễ hội lễ kỷ niệm người mexico pinata piñata buoi tiec keo ky niem", "candy celebrate celebration", "pi_ata candy celebrate celebration buoi tiec keo k"),
    em!("⛏", "pick", 1, "búa búa chim dụng cụ khai mỏ bua bua chim dung cu", "hammer mining pick", "pick hammer mining pick bua bua chim dung cu khai "),
    em!("🛻", "pickup_truck", 7, "nhận hàng ô tô vận tải xe bán tải xe tải nhan hang o to van tai", "automobile car flatbed", "pickup_truck automobile car flatbed nhan hang o to"),
    em!("🥧", "pie", 6, "bánh bí đỏ bột nhào miếng bánh nhồi bánh táo thịt trái cây banh bi do bot nhao", "apple filling fruit", "pie apple filling fruit banh bi do bot nhao mieng "),
    em!("🐖", "pig", 7, "động vật lợn lợn nái thịt lợn thịt xông khói trang trại dong vat lon lon nai", "animal bacon farm", "pig animal bacon farm dong vat lon lon nai thit lo"),
    em!("🐷", "pig_face", 7, "động vật lợn mặt lợn thịt lợn thịt xông khói trang trại dong vat lon mat lon", "animal bacon face", "pig_face animal bacon face dong vat lon mat lon th"),
    em!("🐽", "pig_nose", 7, "động vật lợn mặt mõm lợn mũi ngửi trang trại dong vat lon mat", "animal face farm", "pig_nose animal face farm dong vat lon mat mom lon"),
    em!("🤌", "pinched_fingers", 6, "cái gì cử chỉ tay khum lại kiên nhẫn mỉa mai ngón tay ngón tay khum lại tay thẩm vấn thư giãn cai gi cu chi tay khum lai", "fingers gesture hand", "pinched_fingers fingers gesture hand cai gi cu chi"),
    em!("🏓", "ping_pong", 5, "bóng bàn gậy quả bóng trò chơi vợt đánh bóng bong ban gay qua bong", "ball bat game", "ping_pong ball bat game bong ban gay qua bong tro "),
    em!("♓", "pisces", 1, "con cá cung hoàng đạo lá số tử vi song ngư con ca cung hoang dao la so tu vi", "fish horoscope pisces", "pisces fish horoscope pisces con ca cung hoang dao"),
    em!("🍕", "pizza", 5, "bánh pizza lát phô mai banh pizza lat pho mai", "cheese food hungry", "pizza cheese food hungry banh pizza lat pho mai ba"),
    em!("🪧", "placard", 7, "bảng bảng hiệu biển hiệu cọc phản đối thẻ thể hiện thông báo bang bang hieu bien hieu", "card demonstration notice", "placard card demonstration notice bang bang hieu b"),
    em!("🛐", "place", 7, "nơi thờ phụng tôn giáo tôn sùng noi tho phung ton giao ton sung", "place pray religion", "place place pray religion noi tho phung ton giao t"),
    em!("🪐", "planet", 7, "hành tinh hành tinh có vành đai bao quanh sao thổ sao thổ thần nông thần nông thổ tinh thổ tinh hanh tinh hanh tinh co vanh dai bao quanh sao tho", "planet ringed saturn", "planet planet ringed saturn hanh tinh hanh tinh co"),
    em!("🏵", "plant", 5, "nơ hoa hồng thực vật no hoa hong thuc vat", "plant rosette", "plant plant rosette no hoa hong thuc vat no hoa ho"),
    em!("▶", "play_button", 7, "bên phải mũi tên nút phát phát tam giác ben phai mui ten nut phat", "arrow button play", "play_button arrow button play ben phai mui ten nut"),
    em!("⏯", "play_or_pause_button", 7, "bên phải mũi tên nút phát hoặc tạm dừng phát tạm dừng tam giác ben phai mui ten nut phat hoac tam dung", "arrow button pause", "play_or_pause_button arrow button pause ben phai m"),
    em!("🛝", "playground_slide", 7, "cầu trượt chơi khu vui chơi cau truot choi khu vui choi", "amusement park play", "playground_slide amusement park play cau truot cho"),
    em!("🪠", "plunger", 7, "dụng cụ thông tắc hút lực cốc nhà vệ sinh thợ sửa ống nước dung cu thong tac hut luc coc", "cup force plumber", "plunger cup force plumber dung cu thong tac hut lu"),
    em!("➕", "plus", 7, "+ cộng dấu toán + cong dau", "+ plus", "plus + plus + cong dau toan + cong dau"),
    em!("🐩", "poodle", 7, "chó xù cún động vật cho xu cun dong vat", "animal dog fluffy", "poodle animal dog fluffy cho xu cun dong vat cho x"),
    em!("🍿", "popcorn", 5, "bỏng ngô phim bong ngo phim", "corn movie pop", "popcorn corn movie pop bong ngo phim bong ngo phim"),
    em!("🏤", "post_office", 5, "bưu điện kiểu châu âu buu dien kieu chau au", "building european office", "post_office building european office buu dien kieu"),
    em!("🍲", "pot_of_food", 5, "hầm nồi nồi thức ăn súp ham noi noi thuc an", "food pot soup", "pot_of_food food pot soup ham noi noi thuc an sup "),
    em!("🥔", "potato", 6, "khoai tây thức ăn thực vật khoai tay thuc an thuc vat", "food potato vegetable", "potato food potato vegetable khoai tay thuc an thu"),
    em!("🍗", "poultry_leg", 5, "chân đói đùi gà gà gà tây gia cầm xương chan doi dui ga", "bone chicken drumstick", "poultry_leg bone chicken drumstick chan doi dui ga"),
    em!("💷", "pound_banknote", 2, "bảng hoá đơn tiền tiền giấy tiền giấy bảng tiền tệ bang hoa don tien", "bank banknote bill", "pound_banknote bank banknote bill bang hoa don tie"),
    em!("😾", "pouting_cat", 1, "hờn dỗi mặt mặt mèo hờn dỗi mèo hon doi mat mat meo hon doi", "animal cat face", "pouting_cat animal cat face hon doi mat mat meo ho"),
    em!("🙏", "pray", 1, "cảm ơn cầu nguyện chắp tay hỏi làm ơn tay cam on cau nguyen chap tay camon thanks ty", "appreciate ask beg", "pray appreciate ask beg cam on cau nguyen chap tay"),
    em!("🤰", "pregnant", 6, "mang thai người phụ nữ có thai phụ nữ phụ nữ mang thai mang thai nguoi phu nu co thai phu nu", "pregnant woman", "pregnant pregnant woman mang thai nguoi phu nu co "),
    em!("🫄", "pregnant_person", 7, "bụng bầu căng phồng có thai người mang bầu no đủ bung bau cang phong co thai", "belly bloated full", "pregnant_person belly bloated full bung bau cang p"),
    em!("🤴", "prince", 6, "cổ tích giả tưởng hoàng gia hoàng tử vua vương miện co tich gia tuong hoang gia", "crown fairy fairytale", "prince crown fairy fairytale co tich gia tuong hoa"),
    em!("👸", "princess", 2, "cổ tích công chúa giả tưởng hoàng gia hoàng hậu vương miện co tich cong chua gia tuong", "crown fairy fairytale", "princess crown fairy fairytale co tich cong chua g"),
    em!("🖨", "printer", 3, "máy in máy tính may in may tinh", "computer printer", "printer computer printer may in may tinh may in ma"),
    em!("🟪", "purple", 7, "hình vuông hình vuông màu tím màu tía màu tím ô vuông hinh vuong hinh vuong mau tim mau tia", "purple square", "purple purple square hinh vuong hinh vuong mau tim"),
    em!("🟣", "purple_circle", 7, "hình tròn hình tròn màu tím màu tím tía vòng tròn hinh tron hinh tron mau tim mau tim", "circle purple", "purple_circle circle purple hinh tron hinh tron ma"),
    em!("🧩", "puzzle_piece", 6, "đầu mối ghép hình ghép vào nhau mảnh trò ghép hình dau moi ghep hinh ghep vao nhau", "clue interlocking jigsaw", "puzzle_piece clue interlocking jigsaw dau moi ghep"),
    em!("🐇", "rabbit", 7, "con thỏ động vật thỏ thú cưng con tho dong vat tho", "animal bunny pet", "rabbit animal bunny pet con tho dong vat tho thu c"),
    em!("🐰", "rabbit_face", 7, "con thỏ động vật mặt thỏ thú cưng con tho dong vat mat", "animal bunny face", "rabbit_face animal bunny face con tho dong vat mat"),
    em!("🦝", "raccoon", 6, "động vật gấu trúc tinh nghịch tò mò dong vat gau truc tinh nghich", "animal curious raccoon", "raccoon animal curious raccoon dong vat gau truc t"),
    em!("🏎", "racing_car", 5, "đua xe xe xe đua dua xe xe xe dua", "car racing zoom", "racing_car car racing zoom dua xe xe xe dua dua xe"),
    em!("📻", "radio", 2, "radio video radio video", "entertainment radio tbt", "radio entertainment radio tbt radio video radio vi"),
    em!("🔘", "radio_button", 3, "hình học nút radio hinh hoc nut radio", "button geometric radio", "radio_button button geometric radio hinh hoc nut r"),
    em!("☢", "radioactive", 1, "ký hiệu phóng xạ ky hieu phong xa", "radioactive sign", "radioactive radioactive sign ky hieu phong xa ky h"),
    em!("🚉", "railway", 7, "đường sắt ga tàu tàu hỏa duong sat ga tau tau hoa", "railway station train", "railway railway station train duong sat ga tau tau"),
    em!("🚃", "railway_car", 7, "điện đường sắt tàu điện tàu hỏa toa tàu xe hơi dien duong sat tau dien", "car electric railway", "railway_car car electric railway dien duong sat ta"),
    em!("🛤", "railway_track", 7, "đường ray tàu hỏa duong ray tau hoa", "railway track train", "railway_track railway track train duong ray tau ho"),
    em!("🙌", "raising_hands", 1, "cử chỉ hai bàn tay giơ lên hoan hô lễ kỷ niệm nâng lên tay cu chi hai ban tay gio len hoan ho", "celebration gesture hand", "raising_hands celebration gesture hand cu chi hai "),
    em!("🍜", "ramen", 5, "bát đũa mỳ mỳ ramen nóng hổi phở súp thức ăn bat dua my pho", "bowl chopsticks food", "ramen bowl chopsticks food bat dua my my ramen non"),
    em!("🐀", "rat", 7, "chuột cống động vật chuot cong dong vat", "animal rat", "rat animal rat chuot cong dong vat chuot cong dong"),
    em!("🪒", "razor", 7, "cạo râu dao cạo dao cạo râu sắc cao rau dao cao dao cao rau", "razor sharp shave", "razor razor sharp shave cao rau dao cao dao cao ra"),
    em!("⏺", "record_button", 7, "ghi lại hình tròn nút ghi ghi lai hinh tron nut ghi", "button circle record", "record_button button circle record ghi lai hinh tr"),
    em!("♻", "recycle", 1, "biểu tượng tái chế tái chế bieu tuong tai che tai che", "recycle recycling symbol", "recycle recycle recycling symbol bieu tuong tai ch"),
    em!("🔴", "red_circle", 3, "đỏ hình học hình tròn hình tròn màu đỏ do hinh hoc hinh tron", "circle geometric red", "red_circle circle geometric red do hinh hoc hinh t"),
    em!("❗", "red_exclamation_mark", 7, "! cảm thán chấm chấm than dấu dấu chấm than dấu chấm than đỏ ! cam than cham", "! bang exclamation", "red_exclamation_mark ! bang exclamation ! cam than"),
    em!("❤", "red_heart", 7, "cảm xúc tình yêu trái tim trái tim màu đỏ cam xuc tinh yeu trai tim", "emotion heart love", "red_heart emotion heart love cam xuc tinh yeu trai"),
    em!("🏮", "red_paper_lantern", 5, "đèn đèn lồng đèn lồng giấy màu đỏ đỏ quán bar den den long den long giay mau do", "bar lantern light", "red_paper_lantern bar lantern light den den long d"),
    em!("❓", "red_question_mark", 7, "chấm câu dấu dấu chấm hỏi hỏi cham cau dau dau cham hoi", "? mark punctuation", "red_question_mark ? mark punctuation cham cau dau "),
    em!("🟥", "red_square", 7, "hình vuông hình vuông màu đỏ màu đỏ ô vuông hinh vuong hinh vuong mau do mau do", "card penalty red", "red_square card penalty red hinh vuong hinh vuong "),
    em!("🔺", "red_triangle_pointed_up", 3, "hình học màu đỏ tam giác màu đỏ trỏ lên trên hinh hoc mau do tam giac mau do tro len tren", "geometric pointed red", "red_triangle_pointed_up geometric pointed red hinh"),
    em!("⛩", "religion", 1, "đền thờ đền thờ nhật bản thần đạo tôn giáo den tho den tho nhat ban than dao", "religion shinto shrine", "religion religion shinto shrine den tho den tho nh"),
    em!("🎗", "reminder_ribbon", 5, "lễ kỷ niệm lời nhắc ruy băng ruy băng nhắc nhở le ky niem loi nhac ruy bang", "celebration reminder ribbon", "reminder_ribbon celebration reminder ribbon le ky "),
    em!("🔁", "repeat_button", 3, "chiều kim đồng hồ lặp lại mũi tên nút lặp lại chieu kim dong ho lap lai mui ten", "arrow button clockwise", "repeat_button arrow button clockwise chieu kim don"),
    em!("🔂", "repeat_single_button", 3, "chiều kim đồng hồ một lần mũi tên nút lặp lại một lần chieu kim dong ho mot lan mui ten", "arrow button clockwise", "repeat_single_button arrow button clockwise chieu "),
    em!("⛑", "rescue_worker_s_helmet", 1, "cái mũ chữ thập cứu khuôn mặt mũ bảo hiểm của lính cứu hộ nón bảo hộ cai mu chu thap cuu", "aid cross face", "rescue_worker_s_helmet aid cross face cai mu chu t"),
    em!("🚻", "restroom", 7, "nhà vệ sinh phòng vệ sinh wc nha ve sinh phong ve sinh wc", "bathroom lavatory restroom", "restroom bathroom lavatory restroom nha ve sinh ph"),
    em!("◀", "reverse_button", 7, "mũi tên nút tua lại tam giác trái tua lại mui ten nut tua lai tam giac", "arrow button left", "reverse_button arrow button left mui ten nut tua l"),
    em!("🦏", "rhinoceros", 6, "động vật tê giác dong vat te giac", "animal rhinoceros", "rhinoceros animal rhinoceros dong vat te giac dong"),
    em!("🎀", "ribbon", 5, "lễ kỷ niệm ruy băng le ky niem ruy bang", "celebration ribbon", "ribbon celebration ribbon le ky niem ruy bang le k"),
    em!("🍙", "rice_ball", 5, "cơm cơm nắm nhật bản com com nam nhat ban", "ball food japanese", "rice_ball ball food japanese com com nam nhat ban "),
    em!("➡", "right_arrow", 7, "chính đông hướng mũi tên mũi tên phải chinh dong huong", "arrow cardinal direction", "right_arrow arrow cardinal direction chinh dong hu"),
    em!("⤵", "right_arrow_curving_down", 7, "mũi tên mũi tên phải cong xuống xuống mui ten mui ten phai cong xuong xuong", "arrow curving down", "right_arrow_curving_down arrow curving down mui te"),
    em!("↩", "right_arrow_curving_left", 3, "mũi tên mũi tên phải cong sang trái mui ten mui ten phai cong sang trai", "arrow curving left", "right_arrow_curving_left arrow curving left mui te"),
    em!("⤴", "right_arrow_curving_up", 7, "mũi tên mũi tên phải cong lên mui ten mui ten phai cong len", "arrow curving right", "right_arrow_curving_up arrow curving right mui ten"),
    em!("🤜", "right_facing_fist", 6, "hướng phải nắm đấm nắm đấm hướng sang phải huong phai nam dam nam dam huong sang phai", "fist right-facing rightwards", "right_facing_fist fist right-facing rightwards huo"),
    em!("◗", "right_half_filled_circle", 7, "nửa hình tròn bên phải đặc nua hinh tron ben phai dac", "circle filled half", "right_half_filled_circle circle filled half nua hi"),
    em!("↦", "rightwards_arrow_from_bar", 3, "mũi tên phải từ thanh mui ten phai tu thanh", "arrow bar from", "rightwards_arrow_from_bar arrow bar from mui ten p"),
    em!("↛", "rightwards_arrow_stroke", 3, "mũi tên phải có dấu gạch chéo mui ten phai co dau gach cheo", "arrow rightwards stroke", "rightwards_arrow_stroke arrow rightwards stroke mu"),
    em!("↣", "rightwards_arrow_tail", 3, "mũi tên phải có đuôi mui ten phai co duoi", "arrow rightwards tail", "rightwards_arrow_tail arrow rightwards tail mui te"),
    em!("🫱", "rightwards_hand", 7, "bàn tay bàn tay hướng sang bên phải bên phải sang phải ban tay ban tay huong sang ben phai ben phai", "hand handshake hold", "rightwards_hand hand handshake hold ban tay ban ta"),
    em!("🫸", "rightwards_pushing_hand", 7, "bàn tay bàn tay đẩy sang phải chặn chờ đập tay đẩy dừng dừng lại sang phải thôi từ chối ban tay ban tay day sang phai chan", "block five halt", "rightwards_pushing_hand block five halt ban tay ba"),
    em!("🫺", "rightwards_thumb_sign", 7, "cầm chỉ đó này phải trung lập cam chi do", "grip neutral point", "rightwards_thumb_sign grip neutral point cam chi d"),
    em!("↠", "rightwards_two_headed_arrow", 3, "mũi tên phải hai đầu mui ten phai hai dau", "arrow headed rightwards", "rightwards_two_headed_arrow arrow headed rightward"),
    em!("↝", "rightwards_wave_arrow", 3, "mũi tên sóng phải mui ten song phai", "arrow rightwards wave", "rightwards_wave_arrow arrow rightwards wave mui te"),
    em!("🍠", "roasted_sweet_potato", 5, "đồ ăn khoai khoai lang nướng ngọt nướng do an khoai khoai lang nuong", "food potato roasted", "roasted_sweet_potato food potato roasted do an kho"),
    em!("🤖", "robot", 6, "mặt quỷ rô-bốt mat quy ro-bot", "face monster robot", "robot face monster robot mat quy ro-bot mat quy ro"),
    em!("🚀", "rocket", 7, "di chuyển không gian phóng tên lửa di chuyen khong gian phong", "launch rocket rockets", "rocket launch rocket rockets di chuyen khong gian "),
    em!("🤣", "rolling_on_the_floor_laughing", 6, "cười cười chảy nước mắt cười sung sướng lăn mặt mặt cười lăn cười bò sàn cuoi cuoi chay nuoc mat cuoi sung suong", "crying face floor", "rolling_on_the_floor_laughing crying face floor cu"),
    em!("🐓", "rooster", 7, "chim động vật gà trống chim dong vat ga trong", "animal bird ornithology", "rooster animal bird ornithology chim dong vat ga t"),
    em!("🌹", "rose", 4, "cây hoa hoa hồng màu đỏ sang trọng tình yêu valentine vẻ đẹp cay hoa hoa hong", "beauty elegant flower", "rose beauty elegant flower cay hoa hoa hong mau do"),
    em!("🏉", "rugby_football", 5, "bóng bầu dục bóng đá quả bóng thể thao bong bau duc bong da qua bong", "ball football rugby", "rugby_football ball football rugby bong bau duc bo"),
    em!("🎽", "running_shirt", 5, "áo chạy bộ áo sơ mi chạy bộ khăn quàng vai vận động viên ao chay bo ao so mi chay bo", "athletics running sash", "running_shirt athletics running sash ao chay bo ao"),
    em!("👟", "running_shoe", 2, "giày giày chạy giày chạy bộ giày đế mềm quần áo thể thao giay giay chay giay chay bo", "athletic clothes clothing", "running_shoe athletic clothes clothing giay giay c"),
    em!("😥", "sad_but_relieved_face", 1, "mặt mặt thất vọng nhưng nhẹ nhõm ngạc nhiên nhẹ nhõm thất vọng mat mat that vong nhung nhe nhom ngac nhien", "anxious call close", "sad_but_relieved_face anxious call close mat mat t"),
    em!("♐", "sagittarius", 1, "cung hoàng đạo lá số tử vi người bắn cung nhân mã cung hoang dao la so tu vi nguoi ban cung", "archer horoscope sagittarius", "sagittarius archer horoscope sagittarius cung hoan"),
    em!("⛵", "sailboat", 1, "biển du thuyền khu nghỉ dưỡng thuyền thuyền buồm bien du thuyen khu nghi duong", "boat resort sailboat", "sailboat boat resort sailboat bien du thuyen khu n"),
    em!("🍶", "sake", 5, "chai cốc đồ uống quán ba rượu sake uống chai coc do uong", "bar beverage bottle", "sake bar beverage bottle chai coc do uong quan ba "),
    em!("🧂", "salt", 6, "bình lắc gia vị muối binh lac gia vi muoi", "condiment flavor mad", "salt condiment flavor mad binh lac gia vi muoi bin"),
    em!("🫡", "saluting_face", 7, "chào mặt chào nắng nhà binh ok quân đội vâng chao mat chao nang", "face good luck", "saluting_face face good luck chao mat chao nang nh"),
    em!("🥪", "sandwich", 6, "bánh mỳ bánh mỳ kẹp banh my banh my kep", "bread sandwich", "sandwich bread sandwich banh my banh my kep banh m"),
    em!("🥻", "sari", 6, "đầm quần áo sari trang phục váy xari dam quan ao sari", "clothing dress sari", "sari clothing dress sari dam quan ao sari trang ph"),
    em!("🛰", "satellite", 7, "vệ tinh vũ trụ ve tinh vu tru", "satellite space", "satellite satellite space ve tinh vu tru ve tinh v"),
    em!("🎷", "saxophone", 5, "kèn saxophone nhạc nhạc cụ ken saxophone nhac nhac cu", "instrument music sax", "saxophone instrument music sax ken saxophone nhac "),
    em!("🏫", "school", 5, "tòa nhà trường học toa nha truong hoc", "building school", "school building school toa nha truong hoc toa nha "),
    em!("🦂", "scorpio", 6, "bọ cạp cung bọ cạp cung hoàng đạo bo cap cung bo cap cung hoang dao", "scorpio scorpion scorpius", "scorpio scorpio scorpion scorpius bo cap cung bo c"),
    em!("📜", "scroll", 2, "cuộn giấy cuộn sách giấy cuon giay cuon sach giay", "paper scroll", "scroll paper scroll cuon giay cuon sach giay cuon "),
    em!("🦭", "seal", 6, "chó biển đại dương động vật hải cẩu sư tử biển cho bien dai duong dong vat", "animal lion ocean", "seal animal lion ocean cho bien dai duong dong vat"),
    em!("🌱", "seedling", 4, "cây giống cây non nảy mầm non thực vật cay giong cay non nay mam", "plant sapling seedling", "seedling plant sapling seedling cay giong cay non "),
    em!("🤳", "selfie", 6, "điện thoại máy ảnh tự sướng dien thoai may anh tu suong", "camera phone selfie", "selfie camera phone selfie dien thoai may anh tu s"),
    em!("🕖", "seven_o_clock", 3, "00 7 7:00 bảy đồng hồ giờ 00 7 7:00", "0 7 7:00", "seven_o_clock 0 7 7:00 00 7 7:00 bay dong ho gio 0"),
    em!("🕢", "seven_thirty", 3, "7 7:30 ba mươi bảy bảy giờ ba mươi phút đồng hồ 7 7:30 ba muoi", "30 7 7:30", "seven_thirty 30 7 7:30 7 7:30 ba muoi bay bay gio "),
    em!("🦈", "shark", 6, "cá cá mập động vật ca ca map dong vat", "animal fish shark", "shark animal fish shark ca ca map dong vat ca ca m"),
    em!("🌾", "sheaf_of_rice", 4, "bó lúa bông lúa gạo thực vật bo lua bong lua gao", "ear grain grains", "sheaf_of_rice ear grain grains bo lua bong lua gao"),
    em!("🛡", "shield", 7, "cái khiên vũ khí cai khien vu khi", "shield weapon", "shield shield weapon cai khien vu khi cai khien vu"),
    em!("🚢", "ship", 7, "di chuyển hành khách tàu thủy thuyền di chuyen hanh khach tau thuy", "boat passenger ship", "ship boat passenger ship di chuyen hanh khach tau "),
    em!("🌠", "shooting_star", 4, "ngôi sao phóng rơi sao băng ngoi sao phong roi", "falling night shooting", "shooting_star falling night shooting ngoi sao phon"),
    em!("🩳", "shorts", 7, "bộ đồ tắm quần bơi quần dài quần lót quần soóc bo do tam quan boi quan dai", "bathing pants shorts", "shorts bathing pants shorts bo do tam quan boi qua"),
    em!("🚿", "shower", 7, "nước vòi hoa sen nuoc voi hoa sen", "shower water", "shower shower water nuoc voi hoa sen nuoc voi hoa "),
    em!("🦐", "shrimp", 6, "nhỏ thức ăn tôm tôm cua nho thuc an tom", "food shellfish shrimp", "shrimp food shellfish shrimp nho thuc an tom tom c"),
    em!("🔀", "shuffle_tracks_button", 3, "bắt chéo mũi tên nút xáo trộn bài bat cheo mui ten nut xao tron bai", "arrow button crossed", "shuffle_tracks_button arrow button crossed bat che"),
    em!("🤫", "shushing_face", 6, "im lặng mặt ra dấu suỵt suỵt im lang mat ra dau suyt suyt", "face quiet shh", "shushing_face face quiet shh im lang mat ra dau su"),
    em!("🤘", "sign_of_the_horns", 6, "ký hiệu cặp sừng ngón tay sừng tay tuyệt vời ky hieu cap sung ngon tay sung", "finger hand horns", "sign_of_the_horns finger hand horns ky hieu cap su"),
    em!("🕕", "six_o_clock", 3, "00 6 6:00 đồng hồ giờ sáu 00 6 6:00", "6 6:00 clock", "six_o_clock 6 6:00 clock 00 6 6:00 dong ho gio sau"),
    em!("🕡", "six_thirty", 3, "6 6:30 ba mươi đồng hồ sáu sáu giờ ba mươi phút 6 6:30 ba muoi", "30 6 6:30", "six_thirty 30 6 6:30 6 6:30 ba muoi dong ho sau sa"),
    em!("⛷", "ski", 1, "người trượt tuyết trượt tuyết tuyết nguoi truot tuyet truot tuyet tuyet", "ski skier snow", "ski ski skier snow nguoi truot tuyet truot tuyet t"),
    em!("🎿", "skis", 5, "thể thao trượt tuyết tuyết ván trượt tuyết the thao truot tuyet tuyet", "ski skis snow", "skis ski skis snow the thao truot tuyet tuyet van "),
    em!("💀", "skull", 2, "cái chết đầu lâu mặt quái vật truyện cổ tích cai chet dau lau mat", "body dead death", "skull body dead death cai chet dau lau mat quai va"),
    em!("☠", "skull_and_crossbones", 1, "cái chết đầu lâu đầu lâu xương chéo mặt quái vật sọ xương chéo cai chet dau lau dau lau xuong cheo", "bone crossbones dead", "skull_and_crossbones bone crossbones dead cai chet"),
    em!("🦨", "skunk", 6, "chồn hôi mỹ động vật mùi hôi chon hoi my dong vat mui hoi", "animal skunk stink", "skunk animal skunk stink chon hoi my dong vat mui "),
    em!("😪", "sleepy_face", 1, "buồn buồn ngủ khóc mặt mặt buồn ngủ buon buon ngu khoc", "crying face good", "sleepy_face crying face good buon buon ngu khoc ma"),
    em!("🙁", "slightly_frowning_face", 1, "cau mày mặt mặt hơi cau mày cau may mat mat hoi cau may", "face frown frowning", "slightly_frowning_face face frown frowning cau may"),
    em!("🙂", "slightly_smiling_face", 1, "cười mặt mặt cười mỉm cuoi mat mat cuoi mim", "face happy slightly", "slightly_smiling_face face happy slightly cuoi mat"),
    em!("🛩", "small_airplane", 7, "máy bay nhỏ tàu bay may bay nho tau bay", "aeroplane airplane plane", "small_airplane aeroplane airplane plane may bay nh"),
    em!("🔹", "small_blue_diamond", 3, "hình học hình thoi hình thoi nhỏ màu lam màu lam hinh hoc hinh thoi hinh thoi nho mau lam", "blue diamond geometric", "small_blue_diamond blue diamond geometric hinh hoc"),
    em!("🔸", "small_orange_diamond", 3, "hình học hình thoi hình thoi nhỏ màu cam màu cam hinh hoc hinh thoi hinh thoi nho mau cam", "diamond geometric orange", "small_orange_diamond diamond geometric orange hinh"),
    em!("😄", "smile", 1, "cười mắt mặt mặt cười miệng há mắt cười miệng mở cuoi mat mat", "eye eyes face", "smile eye eyes face cuoi mat mat mat cuoi mieng ha"),
    em!("😻", "smiling_cat_with_heart_eyes", 1, "con mèo hình trái tim khuôn mặt mắt mặt mèo cười mắt hình trái tim nụ cười thân ái con meo hinh trai tim khuon mat", "animal cat eye", "smiling_cat_with_heart_eyes animal cat eye con meo"),
    em!("☺", "smiling_face", 1, "cười mặt thoải mái thư giãn cuoi mat thoai mai", "face happy outlined", "smiling_face face happy outlined cuoi mat thoai ma"),
    em!("🤗", "smiling_face_with_open_hands", 6, "mặt ôm mat om", "face hands hug", "smiling_face_with_open_hands face hands hug mat om"),
    em!("🥲", "smiling_face_with_tear", 6, "biết ơn mặt cười với nước mắt mỉm cười nhẹ nhõm nước mắt tự hào xúc động biet on mat cuoi voi nuoc mat mim cuoi", "face glad grateful", "smiling_face_with_tear face glad grateful biet on "),
    em!("🐌", "snail", 7, "động vật ốc sên thiên nhiên vườn dong vat oc sen thien nhien", "animal escargot garden", "snail animal escargot garden dong vat oc sen thien"),
    em!("🐍", "snake", 7, "chòm sao xà phu cung hoàng đạo động vật rắn vật mang chom sao xa phu cung hoang dao dong vat", "animal bearer ophiuchus", "snake animal bearer ophiuchus chom sao xa phu cung"),
    em!("🏔", "snow_capped_mountain", 5, "đỉnh núi phủ tuyết lạnh núi tuyết dinh nui phu tuyet lanh nui", "cold mountain snow", "snow_capped_mountain cold mountain snow dinh nui p"),
    em!("🏂", "snowboarder", 5, "người trượt ván tuyết trượt tuyết tuyết ván trượt tuyết nguoi truot van tuyet truot tuyet tuyet", "ski snow snowboard", "snowboarder ski snow snowboard nguoi truot van tuy"),
    em!("❄", "snowflake", 7, "bông tuyết lạnh thời tiết tuyết bong tuyet lanh thoi tiet", "cold snow snowflake", "snowflake cold snow snowflake bong tuyet lanh thoi"),
    em!("☃", "snowman", 1, "lạnh người tuyết tuyết lanh nguoi tuyet tuyet", "cold man snow", "snowman cold man snow lanh nguoi tuyet tuyet lanh "),
    em!("⛄", "snowman_without_snow", 1, "lạnh người tuyết người tuyết không có tuyết tuyết lanh nguoi tuyet nguoi tuyet khong co tuyet", "cold man snow", "snowman_without_snow cold man snow lanh nguoi tuye"),
    em!("⚽", "soccer_ball", 1, "bóng đá quả bóng thể thao thể thao vua túc cầu bong da qua bong the thao", "ball football futbol", "soccer_ball ball football futbol bong da qua bong "),
    em!("🧦", "socks", 6, "bít tất tất vớ bit tat tat vo", "socks stocking", "socks socks stocking bit tat tat vo bit tat tat vo"),
    em!("🥎", "softball", 6, "bao tay bóng bóng mềm ném bóng dưới vai thể thao bao tay bong bong mem", "ball glove softball", "softball ball glove softball bao tay bong bong mem"),
    em!("🔜", "soon_arrow", 3, "mũi tên mũi tên soon soon mui ten mui ten soon soon", "arrow brb omw", "soon_arrow arrow brb omw mui ten mui ten soon soon"),
    em!("🆘", "sos_button", 7, "nút sos sos trợ giúp nut sos sos tro giup", "button help sos", "sos_button button help sos nut sos sos tro giup nu"),
    em!("♠", "spade_suit", 1, "bài bộ bài bích bộ bích trò chơi bai bo bai bich bo bich", "card game spade", "spade_suit card game spade bai bo bai bich bo bich"),
    em!("🍝", "spaghetti", 5, "nhà hàng pasta spaghetti thịt viên thức ăn nha hang pasta spaghetti", "food meatballs pasta", "spaghetti food meatballs pasta nha hang pasta spag"),
    em!("❇", "sparkle", 7, "lấp lánh lap lanh", "* sparkle", "sparkle * sparkle lap lanh lap lanh"),
    em!("🎇", "sparkler", 5, "chói sáng lễ kỷ niệm pháo bông pháo hoa choi sang le ky niem phao bong", "boom celebration fireworks", "sparkler boom celebration fireworks choi sang le k"),
    em!("🙊", "speak_no_evil_monkey", 1, "cấm điều xấu khỉ khỉ không nói điều xấu mặt nói cam dieu xau khi", "animal evil face", "speak_no_evil_monkey animal evil face cam dieu xau"),
    em!("🔉", "speaker_medium_volume", 3, "âm lượng loa trung bình âm thanh trung bình am luong loa trung binh am thanh trung binh", "medium sound speaker", "speaker_medium_volume medium sound speaker am luon"),
    em!("🗣", "speaking_head", 3, "cái đầu đang nói đầu người đang nói hình bóng khuôn mặt nói cai dau dang noi dau nguoi dang noi", "face head silhouette", "speaking_head face head silhouette cai dau dang no"),
    em!("💬", "speech_balloon", 2, "bài diễn văn bóng bong bóng bong bóng lời nói hài hước thoại bai dien van bong bong bong", "balloon bubble comic", "speech_balloon balloon bubble comic bai dien van b"),
    em!("🕷", "spider", 3, "côn trùng nhện con trung nhen", "animal insect spider", "spider animal insect spider con trung nhen con tru"),
    em!("🕸", "spider_web", 3, "mạng nhện nhện mang nhen nhen", "spider web", "spider_web spider web mang nhen nhen mang nhen nhe"),
    em!("🗓", "spiral_calendar", 3, "gáy xoắn lịch lịch gáy xoắn gay xoan lich lich gay xoan", "calendar pad spiral", "spiral_calendar calendar pad spiral gay xoan lich "),
    em!("🐚", "spiral_shell", 7, "bãi biển động vật vỏ vỏ xoắn ốc xoắn ốc bai bien dong vat vo", "animal beach conch", "spiral_shell animal beach conch bai bien dong vat "),
    em!("🚙", "sport_utility_vehicle", 7, "giải trí ô tô tiện ích thể thao xe cộ xe thể thao đa dụng giai tri o to tien ich the thao", "car drive recreational", "sport_utility_vehicle car drive recreational giai "),
    em!("🏅", "sports_medal", 5, "chiến thắng huy chương huy chương thể thao huy chương vàng vô địch chien thang huy chuong huy chuong the thao", "award gold medal", "sports_medal award gold medal chien thang huy chuo"),
    em!("🐳", "spouting_whale", 7, "bãi biển cá voi đại dương động vật khuôn mặt phun nước bai bien ca voi dai duong", "animal beach face", "spouting_whale animal beach face bai bien ca voi d"),
    em!("🦑", "squid", 6, "động vật mực ống thân mềm thức ăn dong vat muc ong than mem", "animal food mollusk", "squid animal food mollusk dong vat muc ong than me"),
    em!("😝", "squinting_face_with_tongue", 1, "hương vị kinh khủng lưỡi mắt mặt mặt thè lưỡi mắt nhắm chặt huong vi kinh khung luoi", "closed eye eyes", "squinting_face_with_tongue closed eye eyes huong v"),
    em!("🏟", "stadium", 5, "sân vận động san van dong", "stadium", "stadium stadium san van dong san van dong"),
    em!("⭐", "star", 3, "ngôi sao sao thiên văn ngoi sao sao thien van", "astronomy medium star", "star astronomy medium star ngoi sao sao thien van "),
    em!("☪", "star_and_crescent", 1, "hồi giáo người theo đạo hồi sao và trăng lưỡi liềm tôn giáo hoi giao nguoi theo dao hoi sao va trang luoi liem", "crescent islam muslim", "star_and_crescent crescent islam muslim hoi giao n"),
    em!("🩺", "stethoscope", 7, "bác sĩ ống nghe tim y tế bac si ong nghe tim", "doctor heart medicine", "stethoscope doctor heart medicine bac si ong nghe "),
    em!("⏹", "stop_button", 7, "dừng hình vuông nút dừng dung hinh vuong nut dung", "button square stop", "stop_button button square stop dung hinh vuong nut"),
    em!("⏱", "stopwatch", 7, "đồng hồ đồng hồ bấm giờ thời gian dong ho dong ho bam gio thoi gian", "clock stopwatch time", "stopwatch clock stopwatch time dong ho dong ho bam"),
    em!("☀", "sun", 1, "mặt trời nắng nóng sáng thời tiết tia mat troi nang nong", "bright rays space", "sun bright rays space mat troi nang nong sang thoi"),
    em!("🌥", "sun_behind_large_cloud", 4, "mặt trời mặt trời sau đám mây lớn mây mat troi mat troi sau dam may lon may", "behind cloud sun", "sun_behind_large_cloud behind cloud sun mat troi m"),
    em!("🌦", "sun_behind_rain_cloud", 4, "mặt trời mặt trời sau đám mây mưa mây mưa mat troi mat troi sau dam may mua may", "behind cloud rain", "sun_behind_rain_cloud behind cloud rain mat troi m"),
    em!("🌤", "sun_behind_small_cloud", 4, "mặt trời mặt trời sau đám mây nhỏ mây mat troi mat troi sau dam may nho may", "behind cloud sun", "sun_behind_small_cloud behind cloud sun mat troi m"),
    em!("🌻", "sunflower", 4, "hoa hoa hướng dương mặt trời thực vật hoa hoa huong duong mat troi", "flower outdoors plant", "sunflower flower outdoors plant hoa hoa huong duon"),
    em!("😎", "sunglasses", 1, "kính mặt mặt cười đeo kính mặt trời phong cách sáng kinh mat mat cuoi deo kinh ngau cool", "awesome beach bright", "sunglasses awesome beach bright kinh mat mat cuoi "),
    em!("🌅", "sunrise", 4, "bình minh buổi sáng mặt trời thiên nhiên binh minh buoi sang mat troi", "morning nature sun", "sunrise morning nature sun binh minh buoi sang mat"),
    em!("🌇", "sunset", 4, "chạng vạng hoàng hôn mặt trời chang vang hoang hon mat troi", "building dusk sun", "sunset building dusk sun chang vang hoang hon mat "),
    em!("🍣", "sushi", 5, "sushi thực phẩm sushi thuc pham", "food sushi", "sushi food sushi sushi thuc pham sushi thuc pham"),
    em!("🚟", "suspension_railway", 7, "đường sắt đường sắt trên cao treo duong sat duong sat tren cao treo", "railway suspension", "suspension_railway railway suspension duong sat du"),
    em!("🦢", "swan", 6, "chim thiên nga thiên nga non vịt con xấu xí chim thien nga thien nga non", "animal bird cygnet", "swan animal bird cygnet chim thien nga thien nga n"),
    em!("💦", "sweat_droplets", 2, "bắn tung tóe giọt mồ hôi giọt nước hài hước mồ hôi nước tập thể dục ban tung toe giot mo hoi giot nuoc", "comic drip droplet", "sweat_droplets comic drip droplet ban tung toe gio"),
    em!("⚧", "symbol", 1, "biểu tượng chuyển giới người chuyển giới bieu tuong chuyen gioi nguoi chuyen gioi", "symbol transgender", "symbol symbol transgender bieu tuong chuyen gioi n"),
    em!("💉", "syringe", 2, "bệnh kim ống tiêm thuốc tiêm vắc-xin benh kim ong tiem", "doctor flu medicine", "syringe doctor flu medicine benh kim ong tiem thuo"),
    em!("👕", "t_shirt", 2, "áo phông áo sơ mi áo thun quần áo ao phong ao so mi ao thun", "blue casual clothes", "t_shirt blue casual clothes ao phong ao so mi ao t"),
    em!("🥡", "takeout_box", 6, "cái xô đũa giao hàng hàu hộp mang đi đồ ăn cai xo dua giao hang", "box chopsticks delivery", "takeout_box box chopsticks delivery cai xo dua gia"),
    em!("🫔", "tamale", 7, "bánh tamale cuốn mexico pamonha thực phẩm banh tamale cuon mexico", "food mexican pamonha", "tamale food mexican pamonha banh tamale cuon mexic"),
    em!("♉", "taurus", 1, "bò đực chòm sao cung hoàng đạo kim ngưu lá số tử vi bo duc chom sao cung hoang dao", "bull horoscope ox", "taurus bull horoscope ox bo duc chom sao cung hoan"),
    em!("🍵", "teacup_without_handle", 5, "cốc đồ uống tách trà tách trà không có quai trà uống coc do uong tach tra", "beverage cup drink", "teacup_without_handle beverage cup drink coc do uo"),
    em!("📆", "tear_off_calendar", 2, "lịch quyển lịch bloc lich quyen lich bloc", "calendar tear-off", "tear_off_calendar calendar tear-off lich quyen lic"),
    em!("🧸", "teddy_bear", 6, "đồ chơi gấu bông nhồi bông vải lông do choi gau bong nhoi bong", "bear plaything plush", "teddy_bear bear plaything plush do choi gau bong n"),
    em!("📞", "telephone_receiver", 2, "điện thoại ống nghe ống nghe điện thoại bàn dien thoai ong nghe ong nghe dien thoai ban", "communication phone receiver", "telephone_receiver communication phone receiver di"),
    em!("📺", "television", 2, "tivi tv video tivi tv video", "television tv video", "television television tv video tivi tv video tivi "),
    em!("🕥", "ten_thirty", 3, "10 10:30 ba mươi đồng hồ mười mười giờ ba mươi phút 10 10:30 ba muoi", "10 10:30 30", "ten_thirty 10 10:30 30 10 10:30 ba muoi dong ho mu"),
    em!("🎾", "tennis", 5, "cái vợt quả bóng quần vợt cai vot qua bong quan vot", "ball racquet sport", "tennis ball racquet sport cai vot qua bong quan vo"),
    em!("⛺", "tent", 1, "cắm trại lều cam trai leu", "camping tent", "tent camping tent cam trai leu cam trai leu"),
    em!("🌡", "thermometer", 4, "nhiệt kế thời tiết nhiet ke thoi tiet", "thermometer weather", "thermometer thermometer weather nhiet ke thoi tiet"),
    em!("🤔", "thinking", 6, "đang suy nghĩ mặt mặt suy nghĩ dang suy nghi mat mat suy nghi think", "chin consider face", "thinking chin consider face dang suy nghi mat mat "),
    em!("🩴", "thong_sandal", 7, "dép dép đi biển dép lê dép xỏ ngón zōri dep dep di bien dep le", "beach flip flop", "thong_sandal beach flip flop dep dep di bien dep l"),
    em!("💭", "thought_balloon", 2, "bong bóng bong bóng suy nghĩ hài hước khí cầu nghĩ bong bong bong bong suy nghi hai huoc", "balloon bubble cartoon", "thought_balloon balloon bubble cartoon bong bong b"),
    em!("🕒", "three_o_clock", 3, "00 3 3:00 ba đồng hồ giờ 00 3 3:00", "3 3:00 clock", "three_o_clock 3 3:00 clock 00 3 3:00 ba dong ho gi"),
    em!("🕞", "three_thirty", 3, "3 3:30 ba ba giờ ba mươi phút ba mươi đồng hồ 3 3:30 ba", "3 3:30 30", "three_thirty 3 3:30 30 3 3:30 ba ba gio ba muoi ph"),
    em!("👎", "thumbsdown", 2, "-1 dấu ra hiệu từ chối không thích ngón tay cái tay xuống -1 dau ra hieu tu choi khong thich dislike", "-1 bad dislike", "thumbsdown -1 bad dislike -1 dau ra hieu tu choi k"),
    em!("👍", "thumbsup", 2, "+1 dấu ra hiệu đồng ý lên ngón tay cái tay +1 dau ra hieu dong y len like", "+1 good hand", "thumbsup +1 good hand +1 dau ra hieu dong y len ng"),
    em!("🐅", "tiger", 7, "dã thú động vật hổ sở thú da thu dong vat ho", "animal big cat", "tiger animal big cat da thu dong vat ho so thu da "),
    em!("🐯", "tiger_face", 7, "dã thú động vật hổ mặt da thu dong vat ho", "animal big cat", "tiger_face animal big cat da thu dong vat ho mat d"),
    em!("⏲", "timer_clock", 7, "đồng hồ đồng hồ hẹn giờ dong ho dong ho hen gio", "clock timer", "timer_clock clock timer dong ho dong ho hen gio do"),
    em!("🚽", "toilet", 7, "bệ xí bồn cầu be xi bon cau", "bathroom toilet", "toilet bathroom toilet be xi bon cau be xi bon cau"),
    em!("🗼", "tokyo", 3, "tháp tokyo thap tokyo", "tokyo tower", "tokyo tokyo tower thap tokyo thap tokyo"),
    em!("🍅", "tomato", 5, "cà chua rau thực vật ca chua rau thuc vat", "food fruit tomato", "tomato food fruit tomato ca chua rau thuc vat ca c"),
    em!("👅", "tongue", 7, "cơ thể lưỡi co the luoi", "body lick slurp", "tongue body lick slurp co the luoi co the luoi"),
    em!("🧰", "toolbox", 6, "cơ khí dụng cụ hòm hộp dụng cụ thợ máy co khi dung cu hom", "box chest mechanic", "toolbox box chest mechanic co khi dung cu hom hop "),
    em!("🔝", "top_arrow", 3, "lên mũi tên mũi tên top top len mui ten mui ten top", "arrow homie top", "top_arrow arrow homie top len mui ten mui ten top "),
    em!("🎩", "top_hat", 5, "cái mũ đầu mũ chóp cao quần áo cai mu dau mu chop cao", "clothes clothing fancy", "top_hat clothes clothing fancy cai mu dau mu chop "),
    em!("🌪", "tornado", 4, "cơn lốc lốc xoáy mây thời tiết con loc loc xoay may", "cloud tornado weather", "tornado cloud tornado weather con loc loc xoay may"),
    em!("🖲", "trackball", 3, "bi xoay máy tính bi xoay may tinh", "computer trackball", "trackball computer trackball bi xoay may tinh bi x"),
    em!("🚜", "tractor", 7, "máy kéo xe cộ may keo xe co", "tractor vehicle", "tractor tractor vehicle may keo xe co may keo xe c"),
    em!("™", "trade_mark", 7, "dấu nhãn hiệu tm dau nhan hieu tm", "mark tm trade", "trade_mark mark tm trade dau nhan hieu tm dau nhan"),
    em!("🚆", "train", 7, "đường sắt tàu hỏa duong sat tau hoa", "arrived choo railway", "train arrived choo railway duong sat tau hoa duong"),
    em!("🚊", "tram", 7, "ô tô điện xe điện o to dien xe dien", "tram trolleybus", "tram tram trolleybus o to dien xe dien o to dien x"),
    em!("🚋", "tram_car", 7, "ô tô điện tàu điện toa xe xe điện o to dien tau dien toa xe", "bus car tram", "tram_car bus car tram o to dien tau dien toa xe xe"),
    em!("📐", "triangular_ruler", 2, "bộ tam giác thước kẻ thước tam giác bo tam giac thuoc ke", "angle math rule", "triangular_ruler angle math rule bo tam giac thuoc"),
    em!("🧌", "troll", 6, "giả tưởng người khổng lồ độc ác quái vật truyện cổ tích gia tuong nguoi khong lo doc ac quai vat", "fairy fantasy monster", "troll fairy fantasy monster gia tuong nguoi khong "),
    em!("🚎", "trolleybus", 7, "ô tô điện xe buýt xe điện xe goòng o to dien xe buyt xe dien", "bus tram trolley", "trolleybus bus tram trolley o to dien xe buyt xe d"),
    em!("🍹", "tropical_drink", 5, "đồ uống đồ uống nhiệt đới nhiệt đới quán bar do uong do uong nhiet doi nhiet doi", "alcohol bar booze", "tropical_drink alcohol bar booze do uong do uong n"),
    em!("🐠", "tropical_fish", 7, "cá cá nhiệt đới động vật nhiệt đới ca ca nhiet doi dong vat", "animal fish fishes", "tropical_fish animal fish fishes ca ca nhiet doi d"),
    em!("🎺", "trumpet", 5, "kèn trumpet nhạc nhạc cụ ken trumpet nhac nhac cu", "instrument music trumpet", "trumpet instrument music trumpet ken trumpet nhac "),
    em!("🌷", "tulip", 4, "hoa hoa tulip thực vật hoa hoa tulip thuc vat", "blossom flower growth", "tulip blossom flower growth hoa hoa tulip thuc vat"),
    em!("🥃", "tumbler_glass", 6, "cốc cốc vại ly đáy phẳng ngụm rượu rượu whisky coc coc vai ly day phang", "glass liquor scotch", "tumbler_glass glass liquor scotch coc coc vai ly d"),
    em!("🦃", "turkey", 6, "chim gà tây tạ ơn chim ga tay ta on", "bird gobble thanksgiving", "turkey bird gobble thanksgiving chim ga tay ta on "),
    em!("🐢", "turtle", 7, "con rùa động vật rùa rùa nước ngọt con rua dong vat rua", "animal terrapin tortoise", "turtle animal terrapin tortoise con rua dong vat r"),
    em!("🕛", "twelve_o_clock", 3, "00 12 12:00 đồng hồ giờ mười hai mười hai giờ 00 12 12:00", "12 12:00 clock", "twelve_o_clock 12 12:00 clock 00 12 12:00 dong ho "),
    em!("🕧", "twelve_thirty", 3, "12 12:30 ba mươi đồng hồ mười hai mười hai giờ ba mươi mười hai giờ ba mươi phút 12 12:30 ba muoi", "12 12:30 30", "twelve_thirty 12 12:30 30 12 12:30 ba muoi dong ho"),
    em!("🐫", "two_hump_camel", 7, "cái bướu con lạc đà động vật lạc đà bactrian lạc đà hai bướu sa mạc cai buou con lac da dong vat", "animal bactrian camel", "two_hump_camel animal bactrian camel cai buou con "),
    em!("🕑", "two_o_clock", 3, "00 2 2:00 đồng hồ giờ hai giờ 00 2 2:00", "2 2:00 clock", "two_o_clock 2 2:00 clock 00 2 2:00 dong ho gio hai"),
    em!("🕝", "two_thirty", 3, "2 2:30 ba mươi đồng hồ hai hai giờ ba mươi phút 2 2:30 ba muoi", "2 2:30 30", "two_thirty 2 2:30 30 2 2:30 ba muoi dong ho hai ha"),
    em!("☂", "umbrella", 1, "cái ô che mưa mưa quần áo cai o che mua mua", "clothing rain umbrella", "umbrella clothing rain umbrella cai o che mua mua "),
    em!("☔", "umbrella_with_rain_drops", 1, "cái ô với những giọt nước mưa chiếc ô mưa ô che mưa quần áo rơi cai o voi nhung giot nuoc mua chiec o mua", "clothing drop drops", "umbrella_with_rain_drops clothing drop drops cai o"),
    em!("🦄", "unicorn", 6, "kỳ lân mặt mặt kỳ lân ky lan mat mat ky lan", "face unicorn", "unicorn face unicorn ky lan mat mat ky lan ky lan "),
    em!("⬆", "up_arrow", 3, "bắc chính hướng mũi tên mũi tên lên bac chinh huong", "arrow cardinal direction", "up_arrow arrow cardinal direction bac chinh huong "),
    em!("🆙", "up_button", 7, "dấu nút up! up dau nut up! up", "button mark up", "up_button button mark up dau nut up! up dau nut up"),
    em!("↕", "up_down_arrow", 3, "mũi tên mũi tên hai chiều mũi tên hai hướng mũi tên lên xuống mui ten mui ten hai chieu mui ten hai huong", "arrow up-down", "up_down_arrow arrow up-down mui ten mui ten hai ch"),
    em!("↨", "up_down_arrow_with_base", 3, "mũi tên lên xuống có nét ngang mui ten len xuong co net ngang", "arrow base down", "up_down_arrow_with_base arrow base down mui ten le"),
    em!("↖", "up_left_arrow", 3, "hướng mũi tên mũi tên lên bên trái nhiều hướng tây bắc huong mui ten mui ten len ben trai", "arrow direction intercardinal", "up_left_arrow arrow direction intercardinal huong "),
    em!("↗", "up_right_arrow", 3, "đông bắc hướng mũi tên mũi tên lên bên phải nhiều hướng dong bac huong mui ten", "arrow direction intercardinal", "up_right_arrow arrow direction intercardinal dong "),
    em!("◠", "upper_half_circle", 7, "nửa hình tròn trên nua hinh tron tren", "circle half upper", "upper_half_circle circle half upper nua hinh tron "),
    em!("◜", "upper_left_quadrant_circular", 7, "cung tròn góc phần tư phía trên bên trái cung tron goc phan tu phia tren ben trai", "arc circular left", "upper_left_quadrant_circular arc circular left cun"),
    em!("◝", "upper_right_quadrant_circular", 7, "cung tròn góc phần tư phía trên bên phải cung tron goc phan tu phia tren ben phai", "arc circular quadrant", "upper_right_quadrant_circular arc circular quadran"),
    em!("🙃", "upside_down_face", 1, "lộn ngược mặt mặt lộn ngược lon nguoc mat mat lon nguoc", "face hehe smile", "upside_down_face face hehe smile lon nguoc mat mat"),
    em!("↥", "upwards_arrow_from_bar", 3, "mũi tên hướng lên từ thanh mui ten huong len tu thanh", "arrow bar from", "upwards_arrow_from_bar arrow bar from mui ten huon"),
    em!("🔼", "upwards_button", 3, "đỏ mũi tên nút nút đi lên do mui ten nut", "arrow button red", "upwards_button arrow button red do mui ten nut nut"),
    em!("↟", "upwards_two_headed_arrow", 3, "mũi tên hướng lên hai đầu mui ten huong len hai dau", "arrow headed two", "upwards_two_headed_arrow arrow headed two mui ten "),
    em!("✌", "victory_hand", 7, "chiến thắng chữ v tay tay chiến thắng v chien thang chu v tay", "hand peace v", "victory_hand hand peace v chien thang chu v tay ta"),
    em!("🎻", "violin", 5, "đàn violin nhạc nhạc cụ dan violin nhac nhac cu", "instrument music violin", "violin instrument music violin dan violin nhac nha"),
    em!("♍", "virgo", 1, "cung hoàng đạo lá số tử vi xử nữ cung hoang dao la so tu vi xu nu", "horoscope virgo zodiac", "virgo horoscope virgo zodiac cung hoang dao la so "),
    em!("🇻🇳", "vn", 7, "vietnam co vn quoc ky vietnam co vn quoc ky", "vietnam flag vn", "vn vietnam flag vn vietnam co vn quoc ky vietnam c"),
    em!("🏐", "volleyball", 5, "bóng chuyền quả bóng trò chơi bong chuyen qua bong tro choi", "ball game volleyball", "volleyball ball game volleyball bong chuyen qua bo"),
    em!("🆚", "vs_button", 7, "đấu với nút vs vs dau voi nut vs vs", "button versus vs", "vs_button button versus vs dau voi nut vs vs dau v"),
    em!("🖖", "vulcan_salute", 3, "ngón tay spock tay tay thần lửa thần lửa ngon tay spock tay", "finger hand hands", "vulcan_salute finger hand hands ngon tay spock tay"),
    em!("🧇", "waffle", 6, "bánh quế bữa sáng cứng cỏi thiếu quyết đoán banh que bua sang cung coi", "breakfast indecisive iron", "waffle breakfast indecisive iron banh que bua sang"),
    em!("🌘", "waning_crescent_moon", 4, "cuối tháng không gian lưỡi liềm mặt trăng trăng lưỡi liềm cuối tháng cuoi thang khong gian luoi liem", "crescent moon space", "waning_crescent_moon crescent moon space cuoi than"),
    em!("⚠️", "warning", 1, "cảnh báo thận trọng canh bao than trong warn", "caution warning", "warning caution warning canh bao than trong canh b"),
    em!("🗑", "wastebasket", 3, "sọt rác sot rac", "can garbage trash", "wastebasket can garbage trash sot rac sot rac"),
    em!("⌚", "watch", 7, "đồng hồ đồng hồ đeo tay thời gian dong ho dong ho deo tay thoi gian", "clock time watch", "watch clock time watch dong ho dong ho deo tay tho"),
    em!("🐃", "water_buffalo", 7, "động vật nước trâu nước vườn thú dong vat nuoc trau nuoc", "animal buffalo water", "water_buffalo animal buffalo water dong vat nuoc t"),
    em!("🚾", "water_closet", 7, "nhà vệ sinh nước phòng vệ sinh wc wc nha ve sinh nuoc phong ve sinh", "bathroom closet lavatory", "water_closet bathroom closet lavatory nha ve sinh "),
    em!("🍉", "watermelon", 5, "dưa hấu hoa quả dua hau hoa qua", "fruit watermelon", "watermelon fruit watermelon dua hau hoa qua dua ha"),
    em!("👋", "wave", 7, "chào chào nhé có ai ở đó không? đang vẫy tay vẫy vẫy tay nè xin chào chao chao nhe co ai o do khong?", "bye cya g2g", "wave bye cya g2g chao chao nhe co ai o do khong? d"),
    em!("🌔", "waxing_gibbous_moon", 4, "mặt trăng trăng khuyết tròn dần mat trang trang khuyet tron dan", "gibbous moon space", "waxing_gibbous_moon gibbous moon space mat trang t"),
    em!("🙀", "weary_cat", 1, "mặt mặt mèo mệt lử mèo mệt mỏi ngạc nhiên ôi mat mat meo met lu meo", "animal cat face", "weary_cat animal cat face mat mat meo met lu meo m"),
    em!("🐋", "whale", 7, "bờ biển cá voi đại dương động vật bo bien ca voi dai duong", "animal beach ocean", "whale animal beach ocean bo bien ca voi dai duong "),
    em!("🛞", "wheel", 7, "bánh xe hình tròn lốp xe xoay banh xe hinh tron lop xe", "car circle tire", "wheel car circle tire banh xe hinh tron lop xe xoa"),
    em!("🦯", "white_cane", 6, "gậy dò đường hỗ trợ tiếp cận khiếm thị mù gay do duong ho tro tiep can khiem thi", "accessibility blind cane", "white_cane accessibility blind cane gay do duong h"),
    em!("⚪", "white_circle", 1, "hình học hình tròn hình tròn màu trắng hinh hoc hinh tron hinh tron mau trang", "circle geometric white", "white_circle circle geometric white hinh hoc hinh "),
    em!("🏳", "white_flag", 5, "cờ trắng vẫy co trang vay", "flag waving white", "white_flag flag waving white co trang vay co trang"),
    em!("💮", "white_flower", 2, "hoa hoa trắng hoa hoa trang", "flower white", "white_flower flower white hoa hoa trang hoa hoa tr"),
    em!("🤍", "white_heart", 6, "màu trắng trái tim trái tim màu trắng mau trang trai tim trai tim mau trang", "143 heart white", "white_heart 143 heart white mau trang trai tim tra"),
    em!("◽", "white_medium_small_square", 7, "hình học hình vuông hình vuông nhỏ vừa màu trắng hinh hoc hinh vuong hinh vuong nho vua mau trang", "geometric medium-small square", "white_medium_small_square geometric medium-small s"),
    em!("◻", "white_medium_square", 7, "hình học hình vuông hình vuông trung bình màu trắng hinh hoc hinh vuong hinh vuong trung binh mau trang", "geometric medium square", "white_medium_square geometric medium square hinh h"),
    em!("▫", "white_small_square", 7, "hình học hình màu trắng hình vuông hình vuông màu trắng hình vuông nhỏ màu trắng hinh hoc hinh mau trang hinh vuong", "geometric small square", "white_small_square geometric small square hinh hoc"),
    em!("🔳", "white_square_button", 3, "hình học hình vuông mờ nút nút hình vuông màu trắng hinh hoc hinh vuong mo", "button geometric outlined", "white_square_button button geometric outlined hinh"),
    em!("🥀", "wilted_flower", 6, "héo hoa heo hoa", "dying flower wilted", "wilted_flower dying flower wilted heo hoa heo hoa"),
    em!("🎐", "wind_chime", 5, "chuông gió kêu vang lễ kỷ niệm chuong gio keu vang", "bell celebration chime", "wind_chime bell celebration chime chuong gio keu v"),
    em!("🍷", "wine_glass", 5, "đồ uống ly ly rượu vang quán ba rượu uống do uong ly ly ruou vang", "alcohol bar beverage", "wine_glass alcohol bar beverage do uong ly ly ruou"),
    em!("😉", "winking_face", 1, "mặt mặt nháy mắt nháy mắt mat mat nhay mat nhay mat", "face flirt heartbreaker", "winking_face face flirt heartbreaker mat mat nhay "),
    em!("😜", "winking_face_with_tongue", 1, "lưỡi mắt mặt mặt lè lưỡi nháy mắt nháy mắt nói đùa luoi mat mat", "crazy epic eye", "winking_face_with_tongue crazy epic eye luoi mat m"),
    em!("🐺", "wolf", 7, "chó sói mặt mặt chó sói cho soi mat mat cho soi", "animal face wolf", "wolf animal face wolf cho soi mat mat cho soi cho "),
    em!("👩", "woman", 2, "người lớn phụ nữ nguoi lon phu nu", "adult lady woman", "woman adult lady woman nguoi lon phu nu nguoi lon "),
    em!("👫", "woman_and_man_holding_hands", 2, "cầm cặp đôi đàn ông nắm tay người đàn ông và phụ nữ nắm tay phụ nữ tay cam cap doi dan ong", "bae bestie bff", "woman_and_man_holding_hands bae bestie bff cam cap"),
    em!("💃", "woman_dancing", 2, "khiêu vũ người phụ nữ đang khiêu vũ nhảy phụ nữ khieu vu nguoi phu nu dang khieu vu nhay", "dance dancer dancing", "woman_dancing dance dancer dancing khieu vu nguoi "),
    em!("👒", "woman_s_hat", 2, "cái mũ mũ phụ nữ phụ nữ quần áo cai mu mu phu nu phu nu", "clothes clothing garden", "woman_s_hat clothes clothing garden cai mu mu phu "),
    em!("👡", "woman_s_sandal", 2, "giày phụ nữ quần áo xăng đan xăng đan nữ giay phu nu quan ao", "clothing sandal shoe", "woman_s_sandal clothing sandal shoe giay phu nu qu"),
    em!("👭", "women_holding_hands", 2, "bạn tốt nhất cặp đôi cặp đôi đồng tính nữ hai người phụ nữ nắm tay phụ nữ tay ban tot nhat cap doi cap doi dong tinh nu", "bae bestie bff", "women_holding_hands bae bestie bff ban tot nhat ca"),
    em!("🚺", "women_s_room", 7, "nhà vệ sinh nhà vệ sinh nữ nữ phòng vệ sinh wc nha ve sinh nha ve sinh nu nu", "bathroom lavatory restroom", "women_s_room bathroom lavatory restroom nha ve sin"),
    em!("🥴", "woozy_face", 6, "chếnh choáng chóng mặt mặt choáng váng mắt đảo điên miệng uốn lượn say xỉn chenh choang chong mat mat choang vang", "dizzy drunk eyes", "woozy_face dizzy drunk eyes chenh choang chong mat"),
    em!("🪱", "worm", 7, "động vật giun giun đất giun đốt ký sinh trùng sâu dong vat giun giun dat", "animal annelid earthworm", "worm animal annelid earthworm dong vat giun giun d"),
    em!("😟", "worried_face", 1, "lo lắng mặt mặt lo lắng lo lang mat mat lo lang", "anxious butterflies face", "worried_face anxious butterflies face lo lang mat "),
    em!("🔧", "wrench", 3, "chìa vặn cờ lê dụng cụ chia van co le dung cu", "home improvement spanner", "wrench home improvement spanner chia van co le dun"),
    em!("✍", "writing_hand", 7, "bàn tay đang viết tay viết ban tay dang viet tay viet", "hand write writing", "writing_hand hand write writing ban tay dang viet "),
    em!("❌", "x", 7, "dấu dấu gạch chéo hủy nhân x dau dau gach cheo huy no", "× cancel cross", "x × cancel cross dau dau gach cheo huy nhan x dau"),
    em!("🧶", "yarn", 6, "cuộn cuộn len đan đan bằng kim móc sợi cuon cuon len dan", "ball crochet knit", "yarn ball crochet knit cuon cuon len dan dan bang "),
    em!("🟡", "yellow_circle", 7, "hình tròn hình tròn màu vàng màu vàng vòng tròn hinh tron hinh tron mau vang mau vang", "circle yellow", "yellow_circle circle yellow hinh tron hinh tron ma"),
    em!("🟨", "yellow_square", 7, "hình vuông hình vuông màu vàng màu vàng ô vuông hinh vuong hinh vuong mau vang mau vang", "card penalty square", "yellow_square card penalty square hinh vuong hinh "),
    em!("💴", "yen_banknote", 2, "hoá đơn tiền tiền giấy tiền giấy yên tiền tệ yên hoa don tien tien giay", "bank banknote bill", "yen_banknote bank banknote bill hoa don tien tien "),
    em!("🤪", "zany_face", 6, "lớn mắt mặt làm trò hề ngốc nhỏ lon mat mat lam tro he", "crazy eye eyes", "zany_face crazy eye eyes lon mat mat lam tro he ng"),
    em!("🦓", "zebra", 6, "ngựa vằn sọc ngua van soc", "animal stripe zebra", "zebra animal stripe zebra ngua van soc ngua van so"),
    em!("🤐", "zipper_mouth_face", 6, "khóa kéo mặt mặt có miệng bị kéo khóa miệng khoa keo mat mat co mieng bi keo khoa", "face keep mouth", "zipper_mouth_face face keep mouth khoa keo mat mat"),
    em!("💤", "zzz", 2, "buồn ngủ đang ngủ hài hước mệt ngất rồi ngủ buon ngu dang ngu hai huoc", "comic good goodnight", "zzz comic good goodnight buon ngu dang ngu hai huo"),
];

/// Bí danh ngắn phổ biến (MS Teams / Slack / tiếng Việt) map sang shortcode chuẩn trong `CATALOG`.
static SHORTCODE_ALIASES: &[(&str, &str)] = &[
    ("+1", "thumbsup"),
    ("-1", "thumbsdown"),
    ("like", "thumbsup"),
    ("dislike", "thumbsdown"),
    ("tim", "heart"),
    ("love", "heart"),
    ("cuoi", "smile"),
    ("haha", "joy"),
    ("lol", "joy"),
    ("khoc", "cry"),
    ("buon", "cry"),
    ("gian", "angry"),
    ("ngau", "sunglasses"),
    ("cool", "sunglasses"),
    ("lua", "fire"),
    ("hot", "fire"),
    ("sao", "star"),
    ("tada", "party"),
    ("chucmung", "party"),
    ("camon", "pray"),
    ("thanks", "pray"),
    ("ty", "pray"),
    ("votay", "clap"),
    ("cafe", "coffee"),
    ("caphe", "coffee"),
    ("bia", "beer"),
    ("trasua", "boba"),
    ("pho", "ramen"),
    ("vietnam", "vn"),
    ("done", "check"),
    ("yes", "check"),
    ("no", "x"),
    ("warn", "warning"),
    ("idea", "bulb"),
    ("think", "thinking"),
    ("hmm", "thinking"),
    ("wow", "astonished"),
    ("hi", "wave"),
    ("bye", "wave"),
    ("dev", "laptop"),
    ("ship", "rocket"),
    ("100", "100"),
];

/// EMOJI-2 — bảng emoticon ASCII ⇒ danh sách shortcode (sinh từ `data/emoji/emoticons.tsv`
/// bằng `cargo xtask --bin gen-emoji`). Sắp theo độ dài giảm dần để khớp chuỗi dài trước.
pub static EMOTICONS: &[(&str, &[&str])] = &[
    ("-_-", &["😑", "😶"]),
    (":'(", &["😢", "😭"]),
    (":-(", &["🙁", "😢"]),
    (":-)", &["😄", "😁"]),
    (":-*", &["😘"]),
    (":-D", &["😁", "😄"]),
    (":-P", &["😜"]),
    (":o)", &["🙂", "🤡"]),
    (";-)", &["😉"]),
    (";o)", &["😄", "😇"]),
    ("</3", &["💔"]),
    (">:(", &["😡", "😠"]),
    (":(", &["🙁", "☹", "😢"]),
    (":)", &["😄", "😁", "😂"]),
    (":*", &["😘"]),
    (":D", &["😁", "😄", "😂"]),
    (":O", &["😲"]),
    (":P", &["😜", "🤪"]),
    (":o", &["😮", "😲"]),
    (":p", &["😜"]),
    (";)", &["😉"]),
    ("<3", &["❤️", "😍"]),
    ("B)", &["😎", "🤓"]),
    ("XD", &["😁", "😂"]),
    ("^^", &["😄", "😁"]),
    ("xD", &["😁", "😂"]),
];
/// EMOJI-2: cac ky tu co the la ky tu CUOI cua mot emoticon (perf gate cho hot path).
pub static EMOTICON_END_CHARS: &[char] = &['(', ')', '*', '-', '3', 'D', 'O', 'P', '^', 'o', 'p'];
/// EMOJI-2: gate O(1) cho hot path — `matches!` biên dịch thành jump-table.
pub const fn is_emoticon_end_char(c: char) -> bool {
    matches!(
        c,
        '(' | ')' | '*' | '-' | '3' | 'D' | 'O' | 'P' | '^' | 'o' | 'p'
    )
}
/// Tra emoticon khớp với đuôi `text` (so sánh theo char, dài nhất trước) — trả danh sách shortcode.
/// An toàn với emoji nhiều byte trong `text` (không cắt byte giữa glyph).
pub fn emoticon_lookup(text: &str) -> Option<&'static [&'static str]> {
    for (emo, scs) in EMOTICONS {
        let n = emo.chars().count();
        if text.chars().count() >= n
            && text
                .chars()
                .rev()
                .take(n)
                .zip(emo.chars().rev())
                .all(|(a, b)| a == b)
        {
            return Some(scs);
        }
    }
    None
}

/// Bộ emoji phổ biến mặc định khi danh sách MRU "Gần đây" còn trống.
static DEFAULT_RECENT_SHORTCODES: &[&str] = &[
    "joy",
    "heart",
    "thumbsup",
    "smile",
    "blush",
    "fire",
    "check",
    "pray",
    "party",
    "clap",
    "thinking",
    "sunglasses",
    "heart_eyes",
    "sob",
    "ok",
    "wave",
    "rocket",
    "sparkles",
    "100",
    "coffee",
    "bulb",
    "warning",
    "x",
    "vn",
];

/// Trạng thái MRU per-engine (G8: chỉ lưu chỉ số mục trong `CATALOG`, tối đa `EMOJI_MRU_CAP`).
#[derive(Debug, Clone, Default)]
pub struct EmojiMru {
    /// Các chỉ số `0..CATALOG.len()` xếp theo mới dùng nhất ở đầu.
    indices: Vec<usize>,
}

impl EmojiMru {
    /// Ghi nhận 1 glyph vừa dùng (từ picker hoặc `:shortcode:`). Bỏ qua nếu không nằm trong `CATALOG`.
    pub fn record(&mut self, glyph: &str) -> bool {
        let Some(idx) = CATALOG.iter().position(|e| e.glyph == glyph) else {
            return false;
        };
        if let Some(pos) = self.indices.iter().position(|&i| i == idx) {
            self.indices.remove(pos);
        }
        self.indices.insert(0, idx);
        if self.indices.len() > EMOJI_MRU_CAP {
            self.indices.truncate(EMOJI_MRU_CAP);
        }
        true
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    pub fn len(&self) -> usize {
        self.indices.len()
    }

    pub fn entries(&self) -> impl Iterator<Item = &'static EmojiEntry> + '_ {
        self.indices.iter().map(|&i| &CATALOG[i])
    }
}

/// EMOJI-4: ngữ cảnh câu cho emoji — chỉ lưu **cặp (từ khoá đã fold, chỉ số CATALOG)**,
/// KHÔNG bao giờ lưu nội dung câu (G8). Dùng để boost emoji từng được chọn sau một từ
/// (vd "chúc mừng :" rồi chọn 🎉 ⇒ về sau gõ "chúc mừng :" thì 🎉 lên đầu danh sách).
#[derive(Debug, Clone, Default)]
pub struct EmojiContext {
    /// Danh sách MRU các cặp (từ khoá fold, chỉ số CATALOG), mới nhất ở đầu.
    pub(crate) pairs: Vec<(String, usize)>,
}

impl EmojiContext {
    /// Hàm dựng const cho static rỗng (hot path đọc không cần cấp phát).
    pub const fn empty() -> Self {
        EmojiContext { pairs: Vec::new() }
    }
}

/// Số cặp ngữ cảnh tối đa (bounded — không lớn theo thời gian).
pub const EMOJI_CTX_CAP: usize = 64;

/// EmojiContext rỗng dùng khi engine chưa học gì — tránh cấp phát ở hot path đọc.
pub static EMPTY_EMOJI_CTX: EmojiContext = EmojiContext::empty();

impl EmojiContext {
    /// Học 1 cặp (từ khoá trước `:`/emoticon, glyph vừa chọn). Trả `true` nếu hợp lệ.
    pub fn record(&mut self, word: &str, glyph: &str) -> bool {
        let w = fold_search_key(word);
        if w.len() < 2 {
            return false;
        }
        let Some(idx) = CATALOG.iter().position(|e| e.glyph == glyph) else {
            return false;
        };
        if let Some(pos) = self.pairs.iter().position(|(x, _)| *x == w) {
            self.pairs.remove(pos);
        }
        self.pairs.insert(0, (w, idx));
        if self.pairs.len() > EMOJI_CTX_CAP {
            self.pairs.truncate(EMOJI_CTX_CAP);
        }
        true
    }

    /// Tra emoji đã được học cho một từ khoá (đã fold hoặc raw — ở đây fold lại cho an toàn).
    pub fn lookup(&self, word: &str) -> Option<usize> {
        let w = fold_search_key(word);
        self.pairs.iter().find(|(x, _)| *x == w).map(|(_, i)| *i)
    }

    pub fn len(&self) -> usize {
        self.pairs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }
}

/// EMOJI-4: boost kết quả tìm kiếm theo ngữ cảnh câu — nếu `ctx_word` (từ ngay trước `:`)
/// đã được học đi với một emoji thì emoji đó được đưa lên **đầu** danh sách.
/// `out` giữ nguyên thứ tự tương đối các mục còn lại.
pub fn apply_context_boost(
    mut out: Vec<&'static EmojiEntry>,
    ctx_word: Option<&str>,
    ctx: &EmojiContext,
) -> Vec<&'static EmojiEntry> {
    let Some(w) = ctx_word else { return out };
    let Some(idx) = ctx.lookup(w) else { return out };
    let entry = &CATALOG[idx];
    if let Some(pos) = out.iter().position(|x| x.glyph == entry.glyph) {
        let e = out.remove(pos);
        out.insert(0, e);
    } else if !out.is_empty() {
        out.insert(0, entry);
    }
    out
}

/// Đưa chuỗi tìm kiếm về ASCII chữ thường không dấu (tiếng Việt + Latin) để so khớp mềm.
/// Fold 1 ký tự sang không dấu ASCII (dùng chung cho cả bản cấp phát và bản stack zero-alloc).
fn fold_char(ch: char) -> Option<char> {
    let folded = match ch {
        'A'..='Z' => (ch as u8 + 32) as char,
        'a'..='z' | '0'..='9' | '_' | '-' | '+' | ' ' => ch,
        'á' | 'à' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ấ' | 'ầ' | 'ẩ'
        | 'ẫ' | 'ậ' | 'Á' | 'À' | 'Ả' | 'Ã' | 'Ạ' | 'Ă' | 'Ắ' | 'Ằ' | 'Ẳ' | 'Ẵ' | 'Ặ' | 'Â'
        | 'Ấ' | 'Ầ' | 'Ẩ' | 'Ẫ' | 'Ậ' => 'a',
        'đ' | 'Đ' => 'd',
        'é' | 'è' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' | 'É' | 'È' | 'Ẻ' | 'Ẽ'
        | 'Ẹ' | 'Ê' | 'Ế' | 'Ề' | 'Ể' | 'Ễ' | 'Ệ' => 'e',
        'í' | 'ì' | 'ỉ' | 'ĩ' | 'ị' | 'Í' | 'Ì' | 'Ỉ' | 'Ĩ' | 'Ị' => 'i',
        'ó' | 'ò' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ớ' | 'ờ' | 'ở'
        | 'ỡ' | 'ợ' | 'Ó' | 'Ò' | 'Ỏ' | 'Õ' | 'Ọ' | 'Ô' | 'Ố' | 'Ồ' | 'Ổ' | 'Ỗ' | 'Ộ' | 'Ơ'
        | 'Ớ' | 'Ờ' | 'Ở' | 'Ỡ' | 'Ợ' => 'o',
        'ú' | 'ù' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' | 'Ú' | 'Ù' | 'Ủ' | 'Ũ'
        | 'Ụ' | 'Ư' | 'Ứ' | 'Ừ' | 'Ử' | 'Ữ' | 'Ự' => 'u',
        'ý' | 'ỳ' | 'ỷ' | 'ỹ' | 'ỵ' | 'Ý' | 'Ỳ' | 'Ỷ' | 'Ỹ' | 'Ỵ' => 'y',
        _ => return None,
    };
    Some(folded)
}

/// EMOJI-6e: một nguồn duy nhất cho khung chi tiết của bảng Emoji đầy đủ (cả tài liệu sinh tự động lẫn UI 3 OS).
/// Phần từ khoá có dấu: trường `vi` = "<có dấu> <bản bỏ dấu>" ⇒ chỉ giữ nửa có dấu cho dễ đọc. Nửa bỏ dấu bắt đầu ở từ
/// ASCII đầu tiên bằng bản bỏ dấu của TỪ ĐẦU, khi mọi từ từ đó trở đi đều ASCII và nửa đầu có ít nhất một từ có dấu;
/// không tìm được ⇒ giữ nguyên chuỗi.
pub fn vi_display_keywords(vi: &str) -> String {
    let t: Vec<&str> = vi.split_whitespace().collect();
    let Some(first) = t.first().map(|w| fold_search_key(w)) else {
        return String::new();
    };
    for k in 1..t.len() {
        if t[k].is_ascii()
            && fold_search_key(t[k]) == first
            && t[..k].iter().any(|w| !w.is_ascii())
            && t[k..].iter().all(|w| w.is_ascii())
        {
            return t[..k].join(" ");
        }
    }
    vi.to_string()
}

pub fn fold_search_key(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if let Some(folded) = fold_char(ch) {
            out.push(folded);
        }
    }
    out.trim().to_string()
}

/// EMOJI-5 — chữ mờ (ghost) emoji khi từ đang gõ là **prefix của một từ khoá emoji**.
///
/// - `typed` fold không dấu; cần tối thiểu 2 ký tự (1 ký tự quá nhiễu).
/// - Rào âm trên chuỗi GỐC: có `:` hoặc bắt đầu bằng `http` (URL/đường dẫn/mã) ⇒ `None`.
/// - Chỉ duyệt bucket của 2 ký tự đầu (`p2_index`, key `[char; 2]` — không cấp phát).
/// - Kết quả deterministic: ưu tiên entry có `shortcode` là prefix của từ đang gõ, rồi từ
///   khớp ĐÚNG (exact), rồi prefix; trong mỗi nhóm lấy entry đầu CATALOG.
///
/// Trả glyph của ứng viên đầu — engine hiển thị chữ mờ, Tab chèn glyph.
pub fn emoji_ghost_for_prefix(typed: &str) -> Option<&'static str> {
    let mut buf = [' '; 40];
    let n = typed.chars().count().min(buf.len());
    for (k, c) in typed.chars().enumerate().take(buf.len()) {
        buf[k] = c;
    }
    emoji_ghost_for_chars(&buf[..n])
}

/// Bản nhận `&[char]` — ZERO heap allocation (CHAN-3 / gate LOOP-5 0-alloc): fold vào buffer
/// stack, p2 là `[char; 2]`, không tạo String/Vec nào.
pub fn emoji_ghost_for_chars(typed: &[char]) -> Option<&'static str> {
    if typed.len() < 2 {
        return None;
    }
    // Rào trên chuỗi GỐC: có ':' hoặc bắt đầu bằng "http" (URL/đường dẫn/mã) ⇒ None.
    if typed.contains(&':') {
        return None;
    }
    if typed.len() >= 4
        && typed[0].eq_ignore_ascii_case(&'h')
        && typed[1].eq_ignore_ascii_case(&'t')
        && typed[2].eq_ignore_ascii_case(&'t')
        && typed[3].eq_ignore_ascii_case(&'p')
    {
        return None;
    }
    // fold không dấu vào buffer stack; chỉ lấy từ đầu tiên (dừng ở whitespace)
    let mut fbuf = [' '; 32];
    let mut flen = 0usize;
    for &c in typed {
        if c.is_whitespace() || flen >= fbuf.len() {
            break;
        }
        if let Some(f) = fold_char(c) {
            fbuf[flen] = f;
            flen += 1;
        }
    }
    let first: &[char] = &fbuf[..flen];
    if first.len() < 2 {
        return None;
    }
    let p2 = [first[0], first[1]];
    // so sánh trên từng char (không cần chuỗi liên tiếp)
    let chars_eq = |w: &str| -> bool {
        w.chars().count() == first.len() && w.chars().zip(first.iter()).all(|(a, &b)| a == b)
    };
    let chars_starts = |w: &str| -> bool {
        w.chars().count() > first.len() && w.chars().zip(first.iter()).all(|(a, &b)| a == b)
    };
    // gom 2 nhóm không cấp phát: mỗi nhóm giữ (best_any, best_sc) — chỉ số nhỏ nhất,
    // trong đó best_sc là entry có shortcode khớp prefix/đúng (ưu tiên trong nhóm)
    let mut exact_any: Option<u32> = None;
    let mut exact_sc: Option<u32> = None;
    let mut pref_any: Option<u32> = None;
    let mut pref_sc: Option<u32> = None;
    if let Some(v) = p2_index().get(&p2) {
        for &(w, i) in v {
            let e = &CATALOG[i as usize];
            let sc_pref = chars_starts(e.shortcode) || chars_eq(e.shortcode);
            if chars_eq(w) {
                if exact_any.is_none_or(|x| i < x) {
                    exact_any = Some(i);
                }
                if sc_pref && exact_sc.is_none_or(|x| i < x) {
                    exact_sc = Some(i);
                }
            } else if chars_starts(w) {
                if pref_any.is_none_or(|x| i < x) {
                    pref_any = Some(i);
                }
                if sc_pref && pref_sc.is_none_or(|x| i < x) {
                    pref_sc = Some(i);
                }
            }
        }
    }
    // thứ tự: exact (shortcode trước) → pref (shortcode trước)
    exact_sc
        .or(exact_any)
        .or(pref_sc)
        .or(pref_any)
        .map(|i| CATALOG[i as usize].glyph)
}

/// Tra shortcode chính xác (không có dấu `:`), hỗ trợ cả bí danh VI/EN phổ biến.
pub fn lookup_shortcode(code: &str) -> Option<&'static EmojiEntry> {
    let key = fold_search_key(code);
    if key.is_empty() {
        return None;
    }
    if let Some(entry) = CATALOG.iter().find(|e| e.shortcode == key) {
        return Some(entry);
    }
    if let Some(&(_, canonical)) = SHORTCODE_ALIASES.iter().find(|&&(a, _)| a == key) {
        return CATALOG.iter().find(|e| e.shortcode == canonical);
    }
    None
}

/// Kiểm tra đuôi `recent` (tính cả dấu `:` vừa gõ ở cuối) có khớp `:shortcode:` không.
///
/// Chống dương tính giả:
/// - Độ dài shortcode trong `2..=24` ký tự ASCII `[a-z0-9_+-]` (chữ thường/số).
/// - Ký tự ngay trước dấu `:` mở (nếu có) KHÔNG được là chữ/số/`:`/`/`/`\`
///   (chặn `http://a:b:`, `12:30:00`, `std::ok:`, `foo:ok:`).
///
/// Trả `(delete_len_before_closing_colon, entry)` — số ký tự đã nằm trong document TRƯỚC
/// phím `:` đóng cần xoá khi thay thế bằng `entry.glyph`.
pub fn match_inline_shortcode(
    recent_before_colon: &[char],
) -> Option<(usize, &'static EmojiEntry)> {
    // Tìm dấu `:` mở gần nhất trong 25 ký tự cuối.
    let len = recent_before_colon.len();
    let max_back = len.min(26);
    let mut open_pos = None;
    for back in 1..=max_back {
        let idx = len - back;
        let c = recent_before_colon[idx];
        if c == ':' {
            open_pos = Some(idx);
            break;
        }
        if !(c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-')) {
            return None;
        }
    }
    let open = open_pos?;
    let code_len = len - open - 1;
    if !(2..=24).contains(&code_len) {
        return None;
    }
    // Ký tự ngay trước `:` mở không được là chữ/số hoặc `:`, `/`, `\`.
    if open > 0 {
        let prev = recent_before_colon[open - 1];
        if prev.is_alphanumeric() || matches!(prev, ':' | '/' | '\\') {
            return None;
        }
    }
    let code: String = recent_before_colon[open + 1..].iter().collect();
    let entry = lookup_shortcode(&code)?;
    // Xoá từ dấu `:` mở tới hết shortcode (= code_len + 1 ký tự đã ở trong document).
    Some((code_len + 1, entry))
}

/// Tìm kiếm emoji cho UI Picker (trả tối đa `limit` mục, xếp hạng theo độ khớp + MRU).
///
/// - `query` rỗng:
///   - `category == 0` (Gần đây): ưu tiên MRU của người dùng, bổ sung `DEFAULT_RECENT_SHORTCODES`.
///   - `category == 1..=7`: trả toàn bộ mục thuộc nhóm đó (ưu tiên MRU lên đầu nhẹ nhàng? Giữ thứ
///     tự nhóm cố định để user dễ nhớ vị trí mắt).
///   - `category == 0xFF` (Tất cả): MRU trước, sau đó phần còn lại của `CATALOG`.
/// - `query` khác rỗng: tìm xuyên toàn bộ `CATALOG` (bỏ qua tab nhóm trừ khi `category` 1..=7
///   được caller yêu cầu lọc? Khi gõ tìm kiếm, tìm xuyên tất cả nhóm giống iOS/Win/Teams!).
///
/// Index bucket: các từ (fold) trong `hay` -> vị trí trong CATALOG.
/// Xây một lần (OnceLock), không I/O lúc chạy tìm kiếm.
fn bucket_index() -> &'static std::collections::HashMap<String, Vec<u32>> {
    static INDEX: std::sync::OnceLock<std::collections::HashMap<String, Vec<u32>>> =
        std::sync::OnceLock::new();
    INDEX.get_or_init(|| {
        let mut m: std::collections::HashMap<String, Vec<u32>> = std::collections::HashMap::new();
        for (i, e) in CATALOG.iter().enumerate() {
            // index trên `hay` (đã fold không dấu) — query fold khớp đúng từ, không lệch dấu
            for w in e.hay.split_whitespace().take(16) {
                m.entry(w.to_string()).or_default().push(i as u32);
            }
        }
        m
    })
}

/// Index thứ cấp theo 2 ký tự đầu: `p2 -> [(từ khoá, chỉ số CATALOG)]` — prefix search chỉ
/// duyệt đúng bucket của cặp ký tự đầu (vài chục mục), lọc `word.starts_with(prefix)` trực
/// tiếp trên từ đã lưu, không phải split lại `hay` của từng entry.
type P2Index = std::collections::HashMap<[char; 2], Vec<(&'static str, u32)>>;

fn p2_index() -> &'static P2Index {
    static P2: std::sync::OnceLock<P2Index> = std::sync::OnceLock::new();
    P2.get_or_init(|| {
        let mut m: P2Index = std::collections::HashMap::new();
        for (w, v) in bucket_index().iter() {
            let mut it = w.chars();
            let (Some(c1), Some(c2)) = (it.next(), it.next()) else {
                continue;
            };
            let e = m.entry([c1, c2]).or_default();
            for &i in v {
                e.push((w.as_str(), i));
            }
        }
        m
    })
}

/// Bucket ứng với token đầu tiên của query: index key là từng từ riêng trong shortcode/en/vi,
/// nên `idx[token]` trả đúng các entry có từ đó. Token 1 ký tự thì quét toàn bộ (ít gặp).
fn bucket_for(q: &str) -> Vec<u32> {
    let Some(first) = q.split_whitespace().next() else {
        return Vec::new();
    };
    if first.chars().count() < 2 {
        return Vec::new();
    }
    // Gom theo 2 ký tự đầu (p2 index) rồi lọc starts_with(first) — hỗ trợ cả prefix mà
    // không phải duyệt toàn bộ từ khoá (bench EMOJI-3: < 50 µs release).
    let mut it = first.chars();
    let (Some(c1), Some(c2)) = (it.next(), it.next()) else {
        return Vec::new();
    };
    // Ưu tiên bucket khớp ĐÚNG từ (nhỏ nhất, nhanh nhất); chỉ khi không có mới gom theo p2.
    if let Some(v) = bucket_index().get(first) {
        return v.clone();
    }
    let p2 = [c1, c2];
    let mut out: Vec<u32> = Vec::new();
    // lọc ngay trong bucket p2 (vài chục mục): giữ entry có từ khoá starts_with(first)
    if let Some(v) = p2_index().get(&p2) {
        for &(w, i) in v {
            if w.starts_with(first) && !out.contains(&i) {
                out.push(i);
            }
        }
    }
    out
}

pub fn search_emojis(
    query: &str,
    category: u8,
    mru: &EmojiMru,
    limit: usize,
) -> Vec<&'static EmojiEntry> {
    if limit == 0 {
        return Vec::new();
    }
    let q = fold_search_key(query);
    if q.is_empty() {
        let mut out = Vec::with_capacity(limit.min(CATALOG.len()));
        if category == CAT_RECENT {
            for e in mru.entries() {
                if out.len() >= limit {
                    break;
                }
                out.push(e);
            }
            for &sc in DEFAULT_RECENT_SHORTCODES {
                if out.len() >= limit {
                    break;
                }
                if let Some(e) = CATALOG.iter().find(|e| e.shortcode == sc) {
                    if !out.iter().any(|x| x.glyph == e.glyph) {
                        out.push(e);
                    }
                }
            }
            return out;
        }
        if category == 0xFF {
            for e in mru.entries() {
                if out.len() >= limit {
                    break;
                }
                out.push(e);
            }
            for e in CATALOG {
                if out.len() >= limit {
                    break;
                }
                if !out.iter().any(|x| x.glyph == e.glyph) {
                    out.push(e);
                }
            }
            return out;
        }
        for e in CATALOG {
            if e.category == category {
                out.push(e);
                if out.len() >= limit {
                    break;
                }
            }
        }
        return out;
    }

    // Truy vấn có chữ: dùng bucket index theo 2 ký tự đầu của từ đầu tiên trong shortcode/en/vi
    // (EMOJI-3: danh mục ~1700 mục, duyệt toàn bộ quá 50 µs; bucket ~vài chục mục ⇒ < 50 µs).
    let tokens: Vec<&str> = q.split_whitespace().collect();
    let bucket = bucket_for(&q);
    let mut scored: Vec<(u32, usize, &'static EmojiEntry)> = Vec::new();
    let iter: Box<dyn Iterator<Item = (usize, &'static EmojiEntry)>> = if bucket.is_empty() {
        Box::new(CATALOG.iter().enumerate())
    } else {
        Box::new(
            bucket
                .iter()
                .map(move |&i| (i as usize, &CATALOG[i as usize])),
        )
    };
    for (idx, e) in iter {
        let mut score = 0u32;
        if e.shortcode == q {
            score = 1000;
        } else if SHORTCODE_ALIASES
            .iter()
            .any(|&(a, c)| a == q && c == e.shortcode)
        {
            score = 950;
        } else if e.shortcode.starts_with(&q) {
            score = 800;
        } else if tokens.iter().all(|t| e.hay.contains(t)) {
            // khớp cả cụm (vd "trai tim") hoặc từ đơn khớp đầu/cả từ
            let phrase = |s: &str| {
                let ws: Vec<&str> = s.split_whitespace().collect();
                ws.windows(tokens.len().max(1)).any(|w| w.join(" ") == q)
                    || ws.iter().any(|w| w == &q || w.starts_with(&q))
            };
            let word_prefix = phrase(e.hay);
            score = if word_prefix { 600 } else { 400 };
        }
        if score > 0 {
            // QA-108: emoji phổ biến đứng trước emoji ít dùng có cùng kiểu khớp — `:pa` ra 🎉 `party`
            // trước `paperclip`/`parrot` (sau khi shortcode có tên thật, nhiều mục cùng tiền tố hơn).
            // +100 không vượt nổi bậc khớp đúng (1000) / alias (950) của mục khác.
            if score < 1000 && DEFAULT_RECENT_SHORTCODES.contains(&e.shortcode) {
                score = score.saturating_add(100);
            }
            if let Some(pos) = mru.indices.iter().position(|&i| i == idx) {
                score = score.saturating_add((EMOJI_MRU_CAP.saturating_sub(pos) as u32) * 4);
            }
            scored.push((score, idx, e));
        }
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    scored.into_iter().take(limit).map(|(_, _, e)| e).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_invariants_size_unique_shortcodes_and_valid_categories() {
        // EMOJI-3: danh mục đầy đủ từ CLDR (Unicode 15.x), ngân sách ≤ 300 KB chuỗi.
        assert!(
            CATALOG.len() >= 1400 && CATALOG.len() <= 2100,
            "kích thước danh mục ngoài dải CLDR: {}",
            CATALOG.len()
        );
        let total_bytes: usize = CATALOG
            .iter()
            .map(|e| e.glyph.len() + e.shortcode.len() + e.vi.len() + e.en.len())
            .sum();
        assert!(
            total_bytes <= 300 * 1024,
            "vượt ngân sách 300 KB: {total_bytes} byte"
        );
        let mut seen_sc = HashSet::new();
        let mut seen_glyph = HashSet::new();
        for e in CATALOG {
            assert!(!e.glyph.is_empty());
            assert!(!e.shortcode.is_empty());
            assert!(
                (CAT_SMILEYS..=CAT_ACTIVITIES).contains(&e.category),
                "category sai: {} ({})",
                e.category,
                e.shortcode
            );
            assert!(
                seen_sc.insert(e.shortcode),
                "trùng shortcode: {}",
                e.shortcode
            );
            assert!(seen_glyph.insert(e.glyph), "trùng glyph: {}", e.glyph);
        }
        for &(alias, canonical) in SHORTCODE_ALIASES {
            assert!(
                CATALOG.iter().any(|e| e.shortcode == canonical),
                "alias `{alias}` trỏ tới shortcode không tồn tại `{canonical}`"
            );
        }
    }

    #[test]
    fn bilingual_diacritic_insensitive_search() {
        let mru = EmojiMru::default();
        let r_vi = search_emojis("cười", 0, &mru, 10);
        let r_ascii = search_emojis("cuoi", 0, &mru, 10);
        assert!(!r_vi.is_empty());
        assert_eq!(r_vi[0].glyph, r_ascii[0].glyph);

        let r_en = search_emojis("fire", 0, &mru, 5);
        assert_eq!(r_en[0].glyph, "🔥");

        let r_tim = search_emojis("tim", 0, &mru, 5);
        assert!(r_tim.iter().any(|e| e.glyph == "❤️"));

        let r_vn = search_emojis("vietnam", 0, &mru, 5);
        assert!(r_vn.iter().any(|e| e.glyph == "🇻🇳"));
    }

    #[test]
    fn mru_bounded_and_ranks_first_in_recent() {
        let mut mru = EmojiMru::default();
        assert!(!mru.record("not-in-catalog"));
        for e in CATALOG.iter().take(40) {
            assert!(mru.record(e.glyph));
        }
        assert_eq!(mru.len(), EMOJI_MRU_CAP);
        assert!(mru.record("🚀"));
        let recent = search_emojis("", CAT_RECENT, &mru, 5);
        assert_eq!(recent[0].glyph, "🚀");
    }

    #[test]
    fn inline_shortcode_matches_cleanly_and_blocks_false_positives() {
        let ok: Vec<char> = "chào :fire".chars().collect();
        let (del, e) = match_inline_shortcode(&ok).expect("phải khớp :fire:");
        assert_eq!(del, 5);
        assert_eq!(e.glyph, "🔥");

        let vi_alias: Vec<char> = ":camon".chars().collect();
        let (del2, e2) = match_inline_shortcode(&vi_alias).expect("phải khớp :camon:");
        assert_eq!(del2, 6);
        assert_eq!(e2.glyph, "🙏");

        // Chống dương tính giả: URL, giờ, Rust/C++ ::, dính liền chữ
        for bad in ["http://a:ok", "12:30", "std::ok", "foo:ok", "::fire", ":a"] {
            let chars: Vec<char> = bad.chars().collect();
            assert!(
                match_inline_shortcode(&chars).is_none(),
                "không được kích hoạt trên `{bad}`"
            );
        }
    }
}
