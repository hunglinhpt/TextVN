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
    em!("🔡", "abcd2", 3, "abcd chữ chữ thường la tinh nhập nhập chữ thường la tinh abcd chu chu thuong", "abcd input latin", "abcd2 abcd input latin abcd chu chu thuong la tinh"),
    em!("👊", "absolutely", 7, "cú đấm nắm đấm nắm tay siết chặt tay cu dam nam dam nam tay", "absolutely agree boom", "absolutely absolutely agree boom cu dam nam dam na"),
    em!("🧽", "absorbing", 6, "bọt biển hấp thụ hút làm sạch vệ sinh xốp bot bien hap thu hut", "absorbing cleaning porous", "absorbing absorbing cleaning porous bot bien hap t"),
    em!("🉑", "acceptable", 7, "“có thể chấp nhận” chữ tượng hình nút tiếng nhật “có thể chấp nhận” tiếng nhật “co the chap nhan” chu tuong hinh nut tieng nhat “co the chap nhan”", "acceptable button ideograph", "acceptable acceptable button ideograph “co the c"),
    em!("♿", "access", 1, "biểu tượng xe lăn lối vào người khuyết tật xe lăn bieu tuong xe lan loi vao nguoi khuyet tat", "access handicap symbol", "access access handicap symbol bieu tuong xe lan lo"),
    em!("🦻", "accessibility", 6, "hỗ trợ hỗ trợ tiếp cận nặng tai tai đeo thiết bị trợ thính ho tro ho tro tiep can nang tai", "accessibility aid ear", "accessibility accessibility aid ear ho tro ho tro "),
    em!("🦮", "accessibility2", 6, "chó dẫn đường dẫn đường hỗ trợ hỗ trợ tiếp cận khiếm thị mù cho dan duong dan duong ho tro", "accessibility animal blind", "accessibility2 accessibility animal blind cho dan "),
    em!("🦾", "accessibility3", 6, "cánh tay giả giả hỗ trợ hỗ trợ tiếp cận canh tay gia gia ho tro", "accessibility arm mechanical", "accessibility3 accessibility arm mechanical canh t"),
    em!("🦯", "accessibility4", 6, "gậy dò đường hỗ trợ tiếp cận khiếm thị mù gay do duong ho tro tiep can khiem thi", "accessibility blind cane", "accessibility4 accessibility blind cane gay do duo"),
    em!("🧏", "accessibility5", 6, "điếc hỗ trợ tiếp cận khiếm thính nghe người khiếm thính tai diec ho tro tiep can khiem thinh", "accessibility deaf ear", "accessibility5 accessibility deaf ear diec ho tro "),
    em!("🛗", "accessibility6", 7, "kéo lên khả năng tiếp cận nhấc thang máy keo len kha nang tiep can nhac", "accessibility elevator hoist", "accessibility6 accessibility elevator hoist keo le"),
    em!("🦿", "accessibility7", 6, "chân giả giả hỗ trợ hỗ trợ tiếp cận chan gia gia ho tro", "accessibility leg mechanical", "accessibility7 accessibility leg mechanical chan g"),
    em!("🦽", "accessibility8", 6, "hỗ trợ tiếp cận trợ năng xe lăn tay ho tro tiep can tro nang xe lan tay", "accessibility manual wheelchair", "accessibility8 accessibility manual wheelchair ho "),
    em!("🦼", "accessibility9", 6, "hỗ trợ tiếp cận trợ năng xe lăn tự động ho tro tiep can tro nang xe lan tu dong", "accessibility motorized wheelchair", "accessibility9 accessibility motorized wheelchair "),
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
    em!("🎟", "admission2", 5, "vào cửa vé vé vào cửa vao cua ve ve vao cua", "admission ticket tickets", "admission2 admission ticket tickets vao cua ve ve "),
    em!("🩷", "adorable", 7, "dễ thương hồng thích trái tim trái tim màu hồng yêu de thuong hong thich", "143 adorable cute", "adorable 143 adorable cute de thuong hong thich tr"),
    em!("💞", "adorbs", 2, "đang quay trái tim xoay vòng dang quay trai tim xoay vong", "143 adorbs anniversary", "adorbs 143 adorbs anniversary dang quay trai tim x"),
    em!("💘", "adorbs2", 2, "mũi tên thần tình yêu trái tim với mũi tên mui ten than tinh yeu trai tim voi mui ten", "143 adorbs arrow", "adorbs2 143 adorbs arrow mui ten than tinh yeu tra"),
    em!("🐶", "adorbs3", 7, "cún động vật mặt thú cưng cun dong vat mat", "adorbs animal dog", "adorbs3 adorbs animal dog cun dong vat mat thu cun"),
    em!("😘", "adorbs4", 1, "hôn mặt mặt đang hôn gió hon mat mat dang hon gio", "adorbs bae blowing", "adorbs4 adorbs bae blowing hon mat mat dang hon gi"),
    em!("🥰", "adore", 6, "mặt cười với 3 trái tim phải lòng yêu yêu quý mat cuoi voi 3 trai tim phai long yeu", "3 adore crush", "adore 3 adore crush mat cuoi voi 3 trai tim phai l"),
    em!("👴", "adult", 2, "cụ ông đàn ông đầu hói già người lớn cu ong dan ong dau hoi", "adult bald elderly", "adult adult bald elderly cu ong dan ong dau hoi gi"),
    em!("👨", "adult2", 2, "đàn ông người lớn dan ong nguoi lon", "adult bro man", "adult2 adult bro man dan ong nguoi lon dan ong ngu"),
    em!("👵", "adult3", 2, "cụ bà già người lớn phụ nữ cu ba gia nguoi lon", "adult elderly grandma", "adult3 adult elderly grandma cu ba gia nguoi lon p"),
    em!("🧓", "adult4", 6, "già giới tính không xác định giới tính trung lập người lớn tuổi gia gioi tinh khong xac dinh gioi tinh trung lap", "adult elderly grandparent", "adult4 adult elderly grandparent gia gioi tinh kho"),
    em!("👩", "adult5", 2, "người lớn phụ nữ nguoi lon phu nu", "adult lady woman", "adult5 adult lady woman nguoi lon phu nu nguoi lon"),
    em!("🧑", "adult6", 6, "giới tính chung giới tính không xác định người người lớn gioi tinh chung gioi tinh khong xac dinh nguoi", "adult person", "adult6 adult person gioi tinh chung gioi tinh khon"),
    em!("🚡", "aerial", 7, "cáp cáp treo đường xe điện toa trần trên không cap cap treo duong xe dien", "aerial cable car", "aerial aerial cable car cap cap treo duong xe dien"),
    em!("🛬", "aeroplane", 7, "đến điểm đến hạ cánh máy bay máy bay đến nơi den diem den ha canh", "aeroplane airplane arrival", "aeroplane aeroplane airplane arrival den diem den "),
    em!("🛫", "aeroplane2", 7, "điểm khởi hành khởi hành làm thủ tục máy bay máy bay khởi hành tàu bay diem khoi hanh khoi hanh lam thu tuc", "aeroplane airplane check-in", "aeroplane2 aeroplane airplane check-in diem khoi h"),
    em!("✈", "aeroplane3", 7, "bay di chuyển máy bay phi cơ tàu bay bay di chuyen may bay", "aeroplane airplane fly", "aeroplane3 aeroplane airplane fly bay di chuyen ma"),
    em!("🛩", "aeroplane4", 7, "máy bay nhỏ tàu bay may bay nho tau bay", "aeroplane airplane plane", "aeroplane4 aeroplane airplane plane may bay nho ta"),
    em!("⚕", "aesculapius", 1, "biểu tượng y tế cán bộ rắn thần y học bieu tuong y te can bo ran than", "aesculapius medical medicine", "aesculapius aesculapius medical medicine bieu tuon"),
    em!("😨", "afraid", 1, "kinh hãi mặt mặt sợ hãi sợ sợ hãi kinh hai mat mat so hai", "afraid anxious blame", "afraid afraid anxious blame kinh hai mat mat so ha"),
    em!("🌍", "africa", 4, "châu âu châu phi địa cầu địa cầu thể hiện châu âu-châu phi thế giới trái đất chau au chau phi dia cau", "africa earth europe", "africa africa earth europe chau au chau phi dia ca"),
    em!("🪮", "afro", 7, "afro chải kiểu tóc afro lược pick tóc afro chai kieu toc afro", "afro comb groom", "afro afro comb groom afro chai kieu toc afro luoc "),
    em!("🦱", "afro2", 6, "quăn tóc xoăn xoăn xù quan toc xoan xoan", "afro curly hair", "afro2 afro curly hair quan toc xoan xoan xu quan t"),
    em!("🔄", "again", 3, "làm mới mũi tên ngược chiều kim đồng nút mũi tên ngược chiều kim đồng hồ tua lại lam moi mui ten nguoc chieu kim dong", "again anticlockwise arrow", "again again anticlockwise arrow lam moi mui ten ng"),
    em!("🤦", "again2", 6, "hoài nghi không tin nổi lại nữa rồi lòng bàn tay mặt người dùng tay che mặt người lấy tay che mặt tay che mặt tức giận hoai nghi khong tin noi lai nua roi", "again bewilder disbelief", "again2 again bewilder disbelief hoai nghi khong ti"),
    em!("🔞", "age", 3, "18 cấm cấm người dưới 18 tuổi giới hạn độ tuổi mười tám vị thành niên 18 cam cam nguoi duoi 18 tuoi", "18 age eighteen", "age 18 age eighteen 18 cam cam nguoi duoi 18 tuoi "),
    em!("🤝", "agreement", 6, "bắt tay đồng ý gặp mặt rung tay bat tay dong y gap mat", "agreement deal hand", "agreement agreement deal hand bat tay dong y gap m"),
    em!("🩼", "aid", 7, "đau gậy gậy chống hỗ trợ di chuyển khuyết tật nạng dau gay gay chong", "aid cane crutch", "aid aid cane crutch dau gay gay chong ho tro di ch"),
    em!("⛑", "aid2", 1, "cái mũ chữ thập cứu khuôn mặt mũ bảo hiểm của lính cứu hộ nón bảo hộ cai mu chu thap cuu", "aid cross face", "aid2 aid cross face cai mu chu thap cuu khuon mat "),
    em!("🪟", "air", 7, "cửa sổ không khí trong lành khung mở trong suốt xem cua so khong khi trong lanh khung", "air frame fresh", "air air frame fresh cua so khong khi trong lanh kh"),
    em!("🚨", "alarm", 7, "ánh sáng cảnh sát đèn hiệu đèn xe cảnh sát quay vòng xe hơi anh sang canh sat den hieu", "alarm alert beacon", "alarm alarm alert beacon anh sang canh sat den hie"),
    em!("⏰", "alarm2", 7, "báo thức đồng hồ đồng hồ báo thức muộn thời gian bao thuc dong ho dong ho bao thuc", "alarm clock hours", "alarm2 alarm clock hours bao thuc dong ho dong ho "),
    em!("🫎", "alces", 7, "động vật động vật có vú gạc nai sừng tấm nai sừng tấm bắc mỹ nai sừng xám dong vat dong vat co vu gac", "alces animal antlers", "alces alces animal antlers dong vat dong vat co vu"),
    em!("🍻", "alcohol", 5, "bia chạm cốc chạm cốc bia đồ uống nước giải khát quán ba bia cham coc cham coc bia", "alcohol bar beer", "alcohol alcohol bar beer bia cham coc cham coc bia"),
    em!("🍷", "alcohol2", 5, "đồ uống ly ly rượu vang quán ba rượu uống do uong ly ly ruou vang", "alcohol bar beverage", "alcohol2 alcohol bar beverage do uong ly ly ruou v"),
    em!("🍹", "alcohol3", 5, "đồ uống đồ uống nhiệt đới nhiệt đới quán bar do uong do uong nhiet doi nhiet doi", "alcohol bar booze", "alcohol3 alcohol bar booze do uong do uong nhiet d"),
    em!("🍸", "alcohol4", 5, "cocktail đồ uống ly quán bar cocktail do uong ly", "alcohol bar booze", "alcohol4 alcohol bar booze cocktail do uong ly qua"),
    em!("⚗", "alembic", 1, "bình chưng cất dụng cụ hóa học binh chung cat dung cu hoa hoc", "alembic chemistry tool", "alembic alembic chemistry tool binh chung cat dung"),
    em!("👾", "alien", 2, "đĩa bay khuôn mặt ngoài trái đất người ngoài hành tinh quái vật quái vật ngoài hành tinh sinh vật dia bay khuon mat ngoai trai dat", "alien creature extraterrestrial", "alien alien creature extraterrestrial dia bay khuo"),
    em!("👽", "alien2", 2, "đĩa bay giả tưởng khuôn mặt ngoài trái đất người ngoài hành tinh sinh vật dia bay gia tuong khuon mat", "alien creature extraterrestrial", "alien2 alien creature extraterrestrial dia bay gia"),
    em!("📡", "aliens", 2, "ăng-ten ăng-ten vệ tinh đĩa vệ tinh ang-ten ang-ten ve tinh dia", "aliens antenna contact", "aliens aliens antenna contact ang-ten ang-ten ve t"),
    em!("🛸", "aliens2", 7, "đĩa bay người ngoài hành tinh ufo dia bay nguoi ngoai hanh tinh ufo", "aliens extra flying", "aliens2 aliens extra flying dia bay nguoi ngoai ha"),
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
    em!("🈷", "amount2", 7, "“số tiền hàng tháng” chữ tượng hình nút tiếng nhật “số tiền hàng tháng” tiếng nhật “so tien hang thang” chu tuong hinh nut tieng nhat “so tien hang thang”", "amount button ideograph", "amount2 amount button ideograph “so tien hang th"),
    em!("🔣", "amp", 3, "〒♪&amp;% nhập nhập biểu tượng 〒♪&amp;% nhap nhap bieu tuong", "&amp; % ♪", "amp &amp; % ♪ 〒♪&amp;% nhap nhap bieu tuong "),
    em!("🏺", "amphora", 5, "bảo bình bình hoàng đạo nấu ăn uống vò hai quai bao binh binh hoang dao", "amphora aquarius cooking", "amphora amphora aquarius cooking bao binh binh hoa"),
    em!("🪬", "amulet", 7, "bùa hộ mệnh fatima hamsa mary miriam sự bảo vệ tay bua ho menh fatima hamsa", "amulet fatima fortune", "amulet amulet fatima fortune bua ho menh fatima ha"),
    em!("🧿", "amulet2", 6, "bùa bùa may mắn nazar hạt mắt ác mê hoặc nhìn bua bua may man nazar hat", "amulet bead blue", "amulet2 amulet bead blue bua bua may man nazar hat"),
    em!("🎢", "amusement", 5, "con lăn công viên giải trí tàu lao dốc tàu lượn siêu tốc con lan cong vien giai tri tau lao doc", "amusement coaster park", "amusement amusement coaster park con lan cong vien"),
    em!("🎡", "amusement2", 5, "bánh xe công viên giải trí đu quay vòng đu quay banh xe cong vien giai tri du quay", "amusement ferris park", "amusement2 amusement ferris park banh xe cong vien"),
    em!("🛝", "amusement3", 7, "cầu trượt chơi khu vui chơi cau truot choi khu vui choi", "amusement park play", "amusement3 amusement park play cau truot choi khu "),
    em!("🫀", "anatomical", 7, "cơ quan cơ quan tim giải phẫu khoa tim mạch màu đỏ nhịp tim trái tim trái tim thật trung tâm co quan co quan tim giai phau", "anatomical beat cardiology", "anatomical anatomical beat cardiology co quan co q"),
    em!("🔱", "anchor", 3, "biểu tượng biểu tượng đinh ba công cụ đinh ba neo tàu bieu tuong bieu tuong dinh ba cong cu", "anchor emblem poseidon", "anchor anchor emblem poseidon bieu tuong bieu tuon"),
    em!("⚓", "anchor2", 1, "dụng cụ mỏ neo tàu dung cu mo neo tau", "anchor ship tool", "anchor2 anchor ship tool dung cu mo neo tau dung c"),
    em!("😇", "angel", 1, "giả tưởng hào quang mặt mặt cười có hào quang ngây thơ thiên thần gia tuong hao quang mat", "angel angelic angels", "angel angel angelic angels gia tuong hao quang mat"),
    em!("👼", "angel2", 2, "bé con mặt thiên thần thiên thần nhỏ truyện cổ tích tưởng tượng be con mat thien than", "angel baby church", "angel2 angel baby church be con mat thien than thi"),
    em!("🪽", "angelic", 7, "bay bay lên cánh chim hàng không thần thoại thiên đường thiên thần bay bay len canh", "angelic ascend aviation", "angelic angelic ascend aviation bay bay len canh c"),
    em!("🗯", "anger", 3, "bong bóng bong bóng góc phải điên khí cầu tức giận bong bong bong bong goc phai dien", "anger angry balloon", "anger anger angry balloon bong bong bong bong goc "),
    em!("💢", "anger2", 2, "biểu tượng giận giữ điên hài hước tức giận bieu tuong gian giu dien hai huoc", "anger angry comic", "anger2 anger angry comic bieu tuong gian giu dien "),
    em!("😡", "anger3", 1, "cơn thịnh nộ điên đỏ hờn dỗi mặt mặt hờn dỗi tức giận con thinh no dien do", "anger angry enraged", "anger3 anger angry enraged con thinh no dien do ho"),
    em!("😤", "anger4", 1, "chiến thắng hân hoan không vui mặt mặt có mũi đang phì hơi tức giận chien thang han hoan khong vui", "anger angry face", "anger4 anger angry face chien thang han hoan khong"),
    em!("📏", "angle", 2, "cạnh thẳng thước kẻ thước thẳng toán canh thang thuoc ke thuoc thang", "angle edge math", "angle angle edge math canh thang thuoc ke thuoc th"),
    em!("📐", "angle2", 2, "bộ tam giác thước kẻ thước tam giác bo tam giac thuoc ke", "angle math rule", "angle2 angle math rule bo tam giac thuoc ke thuoc "),
    em!("😠", "angry", 1, "điên mặt mặt giận giữ tức giận dien mat mat gian giu", "anger angry blame", "angry anger angry blame dien mat mat gian giu tuc "),
    em!("👺", "angry2", 2, "mặt quái vật sinh vật truyện cổ tích tưởng tượng yêu tinh mat quai vat sinh vat", "angry creature face", "angry2 angry creature face mat quai vat sinh vat t"),
    em!("👿", "angry3", 2, "ma quỷ mặt mặt giận dữ có sừng mặt giận giữ có sừng quỷ tiểu yêu tưởng tượng ma quy mat mat gian du co sung", "angry demon devil", "angry3 angry demon devil ma quy mat mat gian du co"),
    em!("😧", "anguished", 1, "đau khổ mặt mặt đau khổ dau kho mat mat dau kho", "anguished face forgot", "anguished anguished face forgot dau kho mat mat da"),
    em!("🐏", "animal", 7, "cung bạch dương cung hoàng đạo cừu cừu đực cung bach duong cung hoang dao cuu", "animal aries horns", "animal animal aries horns cung bach duong cung hoa"),
    em!("🐧", "animal10", 7, "chim chim cánh cụt động vật nam cực chim chim canh cut dong vat", "animal antarctica bird", "animal10 animal antarctica bird chim chim canh cut"),
    em!("🦑", "animal100", 6, "động vật mực ống thân mềm thức ăn dong vat muc ong than mem", "animal food mollusk", "animal100 animal food mollusk dong vat muc ong tha"),
    em!("🦒", "animal101", 6, "đốm hươu cao cổ dom huou cao co", "animal giraffe spots", "animal101 animal giraffe spots dom huou cao co dom"),
    em!("🦍", "animal102", 6, "động vật khỉ đột dong vat khi dot", "animal gorilla", "animal102 animal gorilla dong vat khi dot dong vat"),
    em!("🦔", "animal103", 6, "có gai nhím co gai nhim", "animal hedgehog spiny", "animal103 animal hedgehog spiny co gai nhim co gai"),
    em!("🦛", "animal104", 6, "động vật hà mã dong vat ha ma", "animal hippo hippopotamus", "animal104 animal hippo hippopotamus dong vat ha ma"),
    em!("🕷", "animal105", 3, "côn trùng nhện con trung nhen", "animal insect spider", "animal105 animal insect spider con trung nhen con "),
    em!("🦘", "animal106", 6, "australia chuột túi chuột túi con nhảy thú có túi australia chuot tui chuot tui con", "animal joey jump", "animal106 animal joey jump australia chuot tui chu"),
    em!("🦭", "animal107", 6, "chó biển đại dương động vật hải cẩu sư tử biển cho bien dai duong dong vat", "animal lion ocean", "animal107 animal lion ocean cho bien dai duong don"),
    em!("🦎", "animal108", 6, "bò sát động vật thằn lằn bo sat dong vat than lan", "animal lizard reptile", "animal108 animal lizard reptile bo sat dong vat th"),
    em!("🐀", "animal109", 7, "chuột cống động vật chuot cong dong vat", "animal rat", "animal109 animal rat chuot cong dong vat chuot con"),
    em!("🦧", "animal11", 6, "động vật đười ươi vượn người dong vat duoi uoi vuon nguoi", "animal ape monkey", "animal11 animal ape monkey dong vat duoi uoi vuon "),
    em!("🦏", "animal110", 6, "động vật tê giác dong vat te giac", "animal rhinoceros", "animal110 animal rhinoceros dong vat te giac dong "),
    em!("🦨", "animal111", 6, "chồn hôi mỹ động vật mùi hôi chon hoi my dong vat mui hoi", "animal skunk stink", "animal111 animal skunk stink chon hoi my dong vat "),
    em!("🦓", "animal112", 6, "ngựa vằn sọc ngua van soc", "animal stripe zebra", "animal112 animal stripe zebra ngua van soc ngua va"),
    em!("🐢", "animal113", 7, "con rùa động vật rùa rùa nước ngọt con rua dong vat rua", "animal terrapin tortoise", "animal113 animal terrapin tortoise con rua dong va"),
    em!("🪼", "animal12", 7, "biển bỏng chích động vật không xương sống ối sinh vật biển sinh vật phù du sứa thủy sinh xúc tu bien bong chich", "animal aquarium burn", "animal12 animal aquarium burn bien bong chich dong"),
    em!("🫏", "animal13", 7, "bướng bỉnh con la con lừa động vật động vật có vú lừa thồ buong binh con la con lua", "animal ass burro", "animal13 animal ass burro buong binh con la con lu"),
    em!("🐨", "animal14", 7, "con gấu động vật gấu túi koala úc con gau dong vat gau tui", "animal australia bear", "animal14 animal australia bear con gau dong vat ga"),
    em!("🐑", "animal15", 7, "bồng bềnh cái cừu cừu non động vật lông cừu nông trại bong benh cai cuu", "animal baa ewe", "animal15 animal baa ewe bong benh cai cuu cuu non "),
    em!("🐣", "animal16", 7, "ấp gà gà con gà mới nở ap ga ga con", "animal baby bird", "animal16 animal baby bird ap ga ga con ga moi no a"),
    em!("🐥", "animal17", 7, "chim gà gà con mặt trước gà con chim ga ga con", "animal baby bird", "animal17 animal baby bird chim ga ga con mat truoc"),
    em!("🐤", "animal18", 7, "chim gà gà con chim ga ga con", "animal baby bird", "animal18 animal baby bird chim ga ga con chim ga g"),
    em!("🐷", "animal19", 7, "động vật lợn mặt lợn thịt lợn thịt xông khói trang trại dong vat lon mat lon", "animal bacon face", "animal19 animal bacon face dong vat lon mat lon th"),
    em!("🐐", "animal2", 7, "cung hoàng đạo cung ma kết dê động vật nông trại sữa cung hoang dao cung ma ket de", "animal capricorn farm", "animal2 animal capricorn farm cung hoang dao cung "),
    em!("🐖", "animal20", 7, "động vật lợn lợn nái thịt lợn thịt xông khói trang trại dong vat lon lon nai", "animal bacon farm", "animal20 animal bacon farm dong vat lon lon nai th"),
    em!("🐫", "animal21", 7, "cái bướu con lạc đà động vật lạc đà bactrian lạc đà hai bướu sa mạc cai buou con lac da dong vat", "animal bactrian camel", "animal21 animal bactrian camel cai buou con lac da"),
    em!("🦡", "animal22", 6, "con lửng động vật lửng mật quấy rầy con lung dong vat lung mat", "animal badger honey", "animal22 animal badger honey con lung dong vat lun"),
    em!("🐼", "animal23", 7, "gấu trúc mặt mặt gấu trúc gau truc mat mat gau truc", "animal bamboo face", "animal23 animal bamboo face gau truc mat mat gau t"),
    em!("🐵", "animal24", 7, "động vật khỉ khuôn mặt quả chuối dong vat khi khuon mat", "animal banana face", "animal24 animal banana face dong vat khi khuon mat"),
    em!("🐒", "animal25", 7, "chuối con khỉ động vật khỉ quả chuối chuoi con khi dong vat", "animal banana monkey", "animal25 animal banana monkey chuoi con khi dong v"),
    em!("🦇", "animal26", 6, "dơi động vật ma cà rồng doi dong vat ma ca rong", "animal bat vampire", "animal26 animal bat vampire doi dong vat ma ca ron"),
    em!("🐚", "animal27", 7, "bãi biển động vật vỏ vỏ xoắn ốc xoắn ốc bai bien dong vat vo", "animal beach conch", "animal27 animal beach conch bai bien dong vat vo v"),
    em!("🐬", "animal28", 7, "bãi biển cá heo chân chèo đại dương động vật bai bien ca heo chan cheo", "animal beach dolphin", "animal28 animal beach dolphin bai bien ca heo chan"),
    em!("🐳", "animal29", 7, "bãi biển cá voi đại dương động vật khuôn mặt phun nước bai bien ca voi dai duong", "animal beach face", "animal29 animal beach face bai bien ca voi dai duo"),
    em!("🐂", "animal3", 7, "bò đực bò mộng cung hoàng đạo cung kim ngưu bo duc bo mong cung hoang dao", "animal animals bull", "animal3 animal animals bull bo duc bo mong cung ho"),
    em!("🐋", "animal30", 7, "bờ biển cá voi đại dương động vật bo bien ca voi dai duong", "animal beach ocean", "animal30 animal beach ocean bo bien ca voi dai duo"),
    em!("🐻", "animal31", 7, "động vật gầm gấu gấu xám mặt mật ong dong vat gam gau", "animal bear face", "animal31 animal bear face dong vat gam gau gau xam"),
    em!("🐍", "animal32", 7, "chòm sao xà phu cung hoàng đạo động vật rắn vật mang chom sao xa phu cung hoang dao dong vat", "animal bearer ophiuchus", "animal32 animal bearer ophiuchus chom sao xa phu c"),
    em!("🦫", "animal33", 6, "động vật hải ly răng xây đập dong vat hai ly rang", "animal beaver dam", "animal33 animal beaver dam dong vat hai ly rang xa"),
    em!("🐝", "animal34", 7, "con ong côn trùng động vật mùa xuân ong mật con ong con trung dong vat", "animal bee bumblebee", "animal34 animal bee bumblebee con ong con trung do"),
    em!("🪲", "animal35", 7, "bọ bọ cánh cứng côn trùng động vật bo bo canh cung con trung", "animal beetle bug", "animal35 animal beetle bug bo bo canh cung con tru"),
    em!("🐞", "animal36", 7, "bọ cánh cứng bọ rùa con bọ rùa côn trùng thiên nhiên bo canh cung bo rua con bo rua", "animal beetle garden", "animal36 animal beetle garden bo canh cung bo rua "),
    em!("🐯", "animal37", 7, "dã thú động vật hổ mặt da thu dong vat ho", "animal big cat", "animal37 animal big cat da thu dong vat ho mat da "),
    em!("🐆", "animal38", 7, "báo hoa mai con báo động vật động vật ăn thịt bao hoa mai con bao dong vat", "animal big cat", "animal38 animal big cat bao hoa mai con bao dong v"),
    em!("🐅", "animal39", 7, "dã thú động vật hổ sở thú da thu dong vat ho", "animal big cat", "animal39 animal big cat da thu dong vat ho so thu "),
    em!("🐈", "animal4", 7, "động vật mèo thú cưng dong vat meo thu cung", "animal animals cat", "animal4 animal animals cat dong vat meo thu cung d"),
    em!("🐔", "animal40", 7, "chim động vật gà chim dong vat ga", "animal bird chicken", "animal40 animal bird chicken chim dong vat ga chim"),
    em!("🦚", "animal41", 6, "chim con công công mái phô trương tự hào chim con cong cong mai", "animal bird colorful", "animal41 animal bird colorful chim con cong cong m"),
    em!("🦢", "animal42", 6, "chim thiên nga thiên nga non vịt con xấu xí chim thien nga thien nga non", "animal bird cygnet", "animal42 animal bird cygnet chim thien nga thien n"),
    em!("🦤", "animal43", 6, "chim cưu động vật gà gà dodo lớn mauritius tuyệt chủng chim cuu dong vat ga", "animal bird dodo", "animal43 animal bird dodo chim cuu dong vat ga ga "),
    em!("🪿", "animal44", 7, "cầm điểu chim con gà con ngỗng con vịt đàn đàn ngỗng động vật kêu khờ dại ngây ngô cam dieu chim con ga", "animal bird duck", "animal44 animal bird duck cam dieu chim con ga con"),
    em!("🦆", "animal45", 6, "chim động vật vịt chim dong vat vit", "animal bird duck", "animal45 animal bird duck chim dong vat vit chim d"),
    em!("🦅", "animal46", 6, "chim đại bàng chim dai bang", "animal bird eagle", "animal46 animal bird eagle chim dai bang chim dai "),
    em!("🦩", "animal47", 6, "hồng hạc nhiệt đới rực rỡ hong hac nhiet doi ruc ro", "animal bird flamboyant", "animal47 animal bird flamboyant hong hac nhiet doi"),
    em!("🐦", "animal48", 7, "chim động vật chim dong vat", "animal bird ornithology", "animal48 animal bird ornithology chim dong vat chi"),
    em!("🦉", "animal49", 6, "chim cú động vật khôn ngoan chim cu dong vat", "animal bird ornithology", "animal49 animal bird ornithology chim cu dong vat "),
    em!("🐄", "animal5", 7, "bò cái bò sữa động vật sữa trang trại bo cai bo sua dong vat", "animal animals cow", "animal5 animal animals cow bo cai bo sua dong vat "),
    em!("🦜", "animal50", 6, "chim con vẹt cướp biển nói chuyện vẹt chim con vet cuop bien", "animal bird ornithology", "animal50 animal bird ornithology chim con vet cuop"),
    em!("🐓", "animal51", 7, "chim động vật gà trống chim dong vat ga trong", "animal bird ornithology", "animal51 animal bird ornithology chim dong vat ga "),
    em!("🦬", "animal52", 6, "bò rừng đàn động vật trâu bo rung dan dong vat", "animal bison buffalo", "animal52 animal bison buffalo bo rung dan dong vat"),
    em!("🦞", "animal53", 6, "càng động vật hải sản tôm hùm xúp tôm cua cang dong vat hai san", "animal bisque claws", "animal53 animal bisque claws cang dong vat hai san"),
    em!("🐡", "animal54", 7, "cá cá bơn cá nóc động vật ca ca bon ca noc", "animal blowfish fish", "animal54 animal blowfish fish ca ca bon ca noc don"),
    em!("🐗", "animal55", 7, "động vật lợn lợn rừng dong vat lon lon rung", "animal boar pig", "animal55 animal boar pig dong vat lon lon rung don"),
    em!("🐃", "animal56", 7, "động vật nước trâu nước vườn thú dong vat nuoc trau nuoc", "animal buffalo water", "animal56 animal buffalo water dong vat nuoc trau n"),
    em!("🦗", "animal57", 6, "bọ bộ cánh thẳng châu chấu côn trùng dế động vật bo bo canh thang chau chau", "animal bug cricket", "animal57 animal bug cricket bo bo canh thang chau "),
    em!("🐛", "animal58", 7, "bọ côn trùng động vật vườn bo con trung dong vat", "animal bug garden", "animal58 animal bug garden bo con trung dong vat v"),
    em!("🐰", "animal59", 7, "con thỏ động vật mặt thỏ thú cưng con tho dong vat mat", "animal bunny face", "animal59 animal bunny face con tho dong vat mat th"),
    em!("🐕", "animal6", 7, "chó thú cưng cho thu cung", "animal animals dog", "animal6 animal animals dog cho thu cung cho thu cu"),
    em!("🐇", "animal60", 7, "con thỏ động vật thỏ thú cưng con tho dong vat tho", "animal bunny pet", "animal60 animal bunny pet con tho dong vat tho thu"),
    em!("🐪", "animal61", 7, "cái bướu con lạc đà động vật lạc đà sa mạc cai buou con lac da dong vat", "animal camel desert", "animal61 animal camel desert cai buou con lac da d"),
    em!("😽", "animal62", 1, "con mèo hôn khuôn mặt mắt mặt mèo hôn mắt nhắm con meo hon khuon mat", "animal cat closed", "animal62 animal cat closed con meo hon khuon mat m"),
    em!("😿", "animal63", 1, "buồn khóc mặt mặt mèo đang khóc mèo nước mắt buon khoc mat", "animal cat cry", "animal63 animal cat cry buon khoc mat mat meo dang"),
    em!("😸", "animal64", 1, "cười cười toét mắt mặt mặt mèo cười toét mắt cười mặt mèo cười tươi với hai mắt híp lại mèo cuoi cuoi toet mat", "animal cat eye", "animal64 animal cat eye cuoi cuoi toet mat mat mat"),
    em!("😻", "animal65", 1, "con mèo hình trái tim khuôn mặt mắt mặt mèo cười mắt hình trái tim nụ cười thân ái con meo hinh trai tim khuon mat", "animal cat eye", "animal65 animal cat eye con meo hinh trai tim khuo"),
    em!("😺", "animal66", 1, "con mèo khuôn mặt mặt mèo cười miệng há mặt mèo cười tươi miệng mở ra nụ cười con meo khuon mat mat meo cuoi mieng ha", "animal cat face", "animal66 animal cat face con meo khuon mat mat meo"),
    em!("😼", "animal67", 1, "châm biếm con mèo khuôn mặt mặt mèo cười gượng mỉa mai nụ cười cham biem con meo khuon mat", "animal cat face", "animal67 animal cat face cham biem con meo khuon m"),
    em!("😹", "animal68", 1, "mặt mặt mèo có nước mắt vui sướng mèo niềm vui nước mắt mat mat meo co nuoc mat vui suong meo", "animal cat face", "animal68 animal cat face mat mat meo co nuoc mat v"),
    em!("🐱", "animal69", 7, "động vật mặt mèo thú cưng dong vat mat meo", "animal cat face", "animal69 animal cat face dong vat mat meo thu cung"),
    em!("🐁", "animal7", 7, "chuột động vật chuot dong vat", "animal animals mouse", "animal7 animal animals mouse chuot dong vat chuot "),
    em!("🙀", "animal70", 1, "mặt mặt mèo mệt lử mèo mệt mỏi ngạc nhiên ôi mat mat meo met lu meo", "animal cat face", "animal70 animal cat face mat mat meo met lu meo me"),
    em!("😾", "animal71", 1, "hờn dỗi mặt mặt mèo hờn dỗi mèo hon doi mat mat meo hon doi", "animal cat face", "animal71 animal cat face hon doi mat mat meo hon d"),
    em!("🐿", "animal72", 7, "con sóc sóc chuột con soc soc chuot", "animal chipmunk squirrel", "animal72 animal chipmunk squirrel con soc soc chuo"),
    em!("🪳", "animal73", 7, "con gián côn trùng động vật con gian con trung dong vat", "animal cockroach insect", "animal73 animal cockroach insect con gian con trun"),
    em!("🐮", "animal74", 7, "bò bò cái động vật mặt sữa trang trại bo bo cai dong vat", "animal cow face", "animal74 animal cow face bo bo cai dong vat mat su"),
    em!("🐙", "animal75", 7, "bạch tuộc đại dương động vật sinh vật bach tuoc dai duong dong vat", "animal creature ocean", "animal75 animal creature ocean bach tuoc dai duong"),
    em!("🐊", "animal76", 7, "cá sấu động vật sở thú ca sau dong vat so thu", "animal crocodile zoo", "animal76 animal crocodile zoo ca sau dong vat so t"),
    em!("🦝", "animal77", 6, "động vật gấu trúc tinh nghịch tò mò dong vat gau truc tinh nghich", "animal curious raccoon", "animal77 animal curious raccoon dong vat gau truc "),
    em!("🦌", "animal78", 6, "động vật hươu dong vat huou", "animal deer", "animal78 animal deer dong vat huou dong vat huou"),
    em!("🐟", "animal79", 7, "cá cung hoàng đạo cung song ngư ca cung hoang dao cung song ngu", "animal dinner fish", "animal79 animal dinner fish ca cung hoang dao cung"),
    em!("🪱", "animal8", 7, "động vật giun giun đất giun đốt ký sinh trùng sâu dong vat giun giun dat", "animal annelid earthworm", "animal8 animal annelid earthworm dong vat giun giu"),
    em!("🪰", "animal80", 7, "bệnh con ruồi côn trùng động vật giòi thối rữa benh con ruoi con trung", "animal disease fly", "animal80 animal disease fly benh con ruoi con trun"),
    em!("🐩", "animal81", 7, "chó xù cún động vật cho xu cun dong vat", "animal dog fluffy", "animal81 animal dog fluffy cho xu cun dong vat cho"),
    em!("🐲", "animal82", 7, "khuôn mặt mặt rồng rồng truyện cổ tích khuon mat mat rong rong", "animal dragon face", "animal82 animal dragon face khuon mat mat rong ron"),
    em!("🐉", "animal83", 7, "động vật hiệp sĩ rồng truyện cổ tích dong vat hiep si rong", "animal dragon fairy", "animal83 animal dragon fairy dong vat hiep si rong"),
    em!("🐴", "animal84", 7, "mặt ngựa mat ngua", "animal dressage equine", "animal84 animal dressage equine mat ngua mat ngua"),
    em!("🙉", "animal85", 1, "cấm điều xấu khỉ khỉ không nghe điều xấu mặt nghe cam dieu xau khi", "animal ears evil", "animal85 animal ears evil cam dieu xau khi khi kho"),
    em!("🐘", "animal86", 7, "động vật voi dong vat voi", "animal elephant", "animal86 animal elephant dong vat voi dong vat voi"),
    em!("🐎", "animal87", 7, "cưỡi ngựa đua ngựa cuoi ngua dua ngua", "animal equestrian farm", "animal87 animal equestrian farm cuoi ngua dua ngua"),
    em!("🐌", "animal88", 7, "động vật ốc sên thiên nhiên vườn dong vat oc sen thien nhien", "animal escargot garden", "animal88 animal escargot garden dong vat oc sen th"),
    em!("🙊", "animal89", 1, "cấm điều xấu khỉ khỉ không nói điều xấu mặt nói cam dieu xau khi", "animal evil face", "animal89 animal evil face cam dieu xau khi khi kho"),
    em!("🐜", "animal9", 7, "côn trùng động vật kiến vườn con trung dong vat kien", "animal ant garden", "animal9 animal ant garden con trung dong vat kien "),
    em!("🦣", "animal90", 6, "có lông động vật lớn ngà tuyệt chủng voi ma mút co long dong vat lon", "animal extinction large", "animal90 animal extinction large co long dong vat "),
    em!("🐽", "animal91", 7, "động vật lợn mặt mõm lợn mũi ngửi trang trại dong vat lon mat", "animal face farm", "animal91 animal face farm dong vat lon mat mom lon"),
    em!("🦊", "animal92", 6, "cáo động vật mặt cao dong vat mat", "animal face fox", "animal92 animal face fox cao dong vat mat cao dong"),
    em!("🐸", "animal93", 7, "ếch mặt ech mat", "animal face frog", "animal93 animal face frog ech mat ech mat"),
    em!("🐹", "animal94", 7, "chuột hamster mặt mặt hamster thú cưng chuot hamster mat mat hamster", "animal face hamster", "animal94 animal face hamster chuot hamster mat mat"),
    em!("🐭", "animal95", 7, "chuột động vật mặt chuot dong vat mat", "animal face mouse", "animal95 animal face mouse chuot dong vat mat chuo"),
    em!("🐺", "animal96", 7, "chó sói mặt mặt chó sói cho soi mat mat cho soi", "animal face wolf", "animal96 animal face wolf cho soi mat mat cho soi "),
    em!("🐠", "animal97", 7, "cá cá nhiệt đới động vật nhiệt đới ca ca nhiet doi dong vat", "animal fish fishes", "animal97 animal fish fishes ca ca nhiet doi dong v"),
    em!("🦈", "animal98", 6, "cá cá mập động vật ca ca map dong vat", "animal fish shark", "animal98 animal fish shark ca ca map dong vat ca c"),
    em!("🦦", "animal99", 6, "bắt cá nghịch ngợm rái cá bat ca nghich ngom rai ca", "animal fishing otter", "animal99 animal fishing otter bat ca nghich ngom r"),
    em!("🦶", "ankle", 6, "bàn chân đá dậm mạnh mắt cá chân ban chan da dam manh", "ankle feet foot", "ankle ankle feet foot ban chan da dam manh mat ca "),
    em!("💕", "anniversary", 2, "hai trái tim hẹn hò hôn yêu hai trai tim hen ho hon", "143 anniversary date", "anniversary 143 anniversary date hai trai tim hen "),
    em!("💝", "anniversary2", 2, "lễ tình yêu ruy băng trái tim trái tim với ruy băng le tinh yeu ruy bang trai tim", "143 anniversary emotion", "anniversary2 143 anniversary emotion le tinh yeu r"),
    em!("💏", "anniversary3", 2, "cặp đôi hẹn hò nụ hôn yêu cap doi hen ho nu hon", "anniversary babe bae", "anniversary3 anniversary babe bae cap doi hen ho n"),
    em!("💑", "anniversary4", 2, "cặp đôi cặp đôi với trái tim yêu cap doi cap doi voi trai tim yeu", "anniversary babe bae", "anniversary4 anniversary babe bae cap doi cap doi "),
    em!("💐", "anniversary5", 2, "bó hoa cây hẹn hò hoa kỷ niệm lãng mạn sinh nhật tình yêu bo hoa cay hen ho", "anniversary birthday bouquet", "anniversary5 anniversary birthday bouquet bo hoa c"),
    em!("😖", "annoyed", 1, "mặt mặt xấu hổ xấu hổ mat mat xau ho xau ho", "annoyed confounded confused", "annoyed annoyed confounded confused mat mat xau ho"),
    em!("🙍", "annoyed2", 1, "bực tức buồn bã cau mày cử chỉ khó chịu không vui người đang cau mày thất vọng buc tuc buon ba cau may", "annoyed disappointed disgruntled", "annoyed2 annoyed disappointed disgruntled buc tuc "),
    em!("🟰", "answer", 7, "bằng dấu bằng đậm toán bang dau bang dam toan", "answer equal equality", "answer answer equal equality bang dau bang dam toa"),
    em!("📶", "antenna", 2, "ăng-ten di động điện thoại vạch ang-ten di dong dien thoai", "antenna bar bars", "antenna antenna bar bars ang-ten di dong dien thoa"),
    em!("🫪", "anxiety", 7, "căng phồng dễ tổn thương hoảng loạn lo lắng ngạc nhiên sốc cang phong de ton thuong hoang loan", "anxiety bloated panic", "anxiety anxiety bloated panic cang phong de ton th"),
    em!("🫦", "anxious", 7, "cắn môi hồi hộp khó chịu lo âu lo lắng sợ hãi tán tỉnh can moi hoi hop kho chiu", "anxious bite biting", "anxious anxious bite biting can moi hoi hop kho ch"),
    em!("😰", "anxious2", 1, "lạnh mặt mặt lo lắng và toát mồ hôi mặt lo lắng và toát mồ hôi mồ hôi vội vã xanh da trời lanh mat mat lo lang va toat mo hoi", "anxious blue cold", "anxious2 anxious blue cold lanh mat mat lo lang va"),
    em!("😟", "anxious3", 1, "lo lắng mặt mặt lo lắng lo lang mat mat lo lang", "anxious butterflies face", "anxious3 anxious butterflies face lo lang mat mat "),
    em!("😥", "anxious4", 1, "mặt mặt thất vọng nhưng nhẹ nhõm ngạc nhiên nhẹ nhõm thất vọng mat mat that vong nhung nhe nhom ngac nhien", "anxious call close", "anxious4 anxious call close mat mat that vong nhun"),
    em!("🧟", "apocalypse", 6, "halloween kinh dị tận thế xác chết sống lại xác sống zombie halloween kinh di tan the", "apocalypse dead halloween", "apocalypse apocalypse dead halloween halloween kin"),
    em!("🪋", "apocalypse2", 7, "đá không gian ngôi sao rơi sao băng tận thế trọng lực da khong gian ngoi sao", "apocalypse falling fireball", "apocalypse2 apocalypse falling fireball da khong g"),
    em!("🙇", "apology", 1, "cầu xin cử chỉ cúi người hối tiếc lấy làm tiếc lời xin lỗi người đang cúi đầu tha thứ tội nghiệp cau xin cu chi cui nguoi", "apology ask beg", "apology apology ask beg cau xin cu chi cui nguoi h"),
    em!("🍎", "apple", 5, "đỏ hoa quả táo do hoa qua tao", "apple diet food", "apple apple diet food do hoa qua tao do hoa qua ta"),
    em!("🥧", "apple2", 6, "bánh bí đỏ bột nhào miếng bánh nhồi bánh táo thịt trái cây banh bi do bot nhao", "apple filling fruit", "apple2 apple filling fruit banh bi do bot nhao mie"),
    em!("🍏", "apple3", 5, "hoa quả táo xanh hoa qua tao xanh", "apple fruit green", "apple3 apple fruit green hoa qua tao xanh hoa qua "),
    em!("🈸", "application", 7, "“đơn xin” chữ tượng hình nút tiếng nhật “đơn xin” tiếng nhật “don xin” chu tuong hinh nut tieng nhat “don xin”", "application button ideograph", "application application button ideograph “don xi"),
    em!("👮", "apprehend", 2, "bắt giữ bị tóm cảnh sát cảnh sát nằm vùng công an dừng xe luật sĩ quan bat giu bi tom canh sat", "apprehend arrest citation", "apprehend apprehend arrest citation bat giu bi tom"),
    em!("♒", "aquarius", 1, "bảo bình cung hoàng đạo lá số tử vi người mang nước bao binh cung hoang dao la so tu vi", "aquarius bearer horoscope", "aquarius aquarius bearer horoscope bao binh cung h"),
    em!("◟", "arc", 7, "cung tròn góc phần tư phía dưới bên trái cung tron goc phan tu phia duoi ben trai", "arc circular left", "arc arc circular left cung tron goc phan tu phia d"),
    em!("◜", "arc2", 7, "cung tròn góc phần tư phía trên bên trái cung tron goc phan tu phia tren ben trai", "arc circular left", "arc2 arc circular left cung tron goc phan tu phia "),
    em!("◞", "arc3", 7, "cung tròn góc phần tư phía dưới bên phải cung tron goc phan tu phia duoi ben phai", "arc circular lower", "arc3 arc circular lower cung tron goc phan tu phia"),
    em!("◝", "arc4", 7, "cung tròn góc phần tư phía trên bên phải cung tron goc phan tu phia tren ben phai", "arc circular quadrant", "arc4 arc circular quadrant cung tron goc phan tu p"),
    em!("🏹", "archer", 5, "cung cung hoàng đạo cung tên cung thủ mũi tên nhân mã cung cung hoang dao cung ten", "archer archery arrow", "archer archer archery arrow cung cung hoang dao cu"),
    em!("♐", "archer2", 1, "cung hoàng đạo lá số tử vi người bắn cung nhân mã cung hoang dao la so tu vi nguoi ban cung", "archer horoscope sagittarius", "archer2 archer horoscope sagittarius cung hoang da"),
    em!("🫓", "arepa", 7, "arepa bánh mì bánh mì dẹt bánh mỳ cắt bánh mỳ cắt lát lavash pita thực phẩm arepa banh mi banh mi det", "arepa bread flatbread", "arepa arepa bread flatbread arepa banh mi banh mi "),
    em!("🫯", "argument", 7, "bất đồng quan điểm cãi nhau cãi vã đánh nhau náo loạn tranh luận vật lộn bat dong quan diem cai nhau cai va", "argument brawl debate", "argument argument brawl debate bat dong quan diem "),
    em!("♈", "aries", 1, "bạch dương chòm sao chòm sao bạch dương cung hoàng đạo cừu đực lá số tử vi bach duong chom sao chom sao bach duong", "aries horoscope ram", "aries aries horoscope ram bach duong chom sao chom"),
    em!("💪", "arm", 2, "bắp tay bắp tay gập lại cơ bắp gập lại hài hước bap tay bap tay gap lai co bap", "arm beast bench", "arm arm beast bench bap tay bap tay gap lai co bap"),
    em!("🪖", "army", 7, "chiến binh mũ bảo hiểm mũ sắt quân đội người lính quân đội quân sự chien binh mu bao hiem mu sat quan doi", "army helmet military", "army army helmet military chien binh mu bao hiem m"),
    em!("🛄", "arrived", 7, "hành lý nhận nơi nhận hành lý hanh ly nhan noi nhan hanh ly", "arrived baggage bags", "arrived arrived baggage bags hanh ly nhan noi nhan"),
    em!("🚆", "arrived2", 7, "đường sắt tàu hỏa duong sat tau hoa", "arrived choo railway", "arrived2 arrived choo railway duong sat tau hoa du"),
    em!("🚈", "arrived3", 7, "đường sắt tàu điện nhẹ xe cộ duong sat tau dien nhe xe co", "arrived light monorail", "arrived3 arrived light monorail duong sat tau dien"),
    em!("🔙", "arrow", 3, "back mũi tên mũi tên back back mui ten mui ten back", "arrow back", "arrow arrow back back mui ten mui ten back back mu"),
    em!("📲", "arrow10", 2, "di động điện thoại điện thoại di động có mũi tên gọi mũi tên nhận di dong dien thoai dien thoai di dong co mui ten", "arrow build call", "arrow10 arrow build call di dong dien thoai dien t"),
    em!("🔂", "arrow11", 3, "chiều kim đồng hồ một lần mũi tên nút lặp lại một lần chieu kim dong ho mot lan mui ten", "arrow button clockwise", "arrow11 arrow button clockwise chieu kim dong ho m"),
    em!("🔁", "arrow12", 3, "chiều kim đồng hồ lặp lại mũi tên nút lặp lại chieu kim dong ho lap lai mui ten", "arrow button clockwise", "arrow12 arrow button clockwise chieu kim dong ho l"),
    em!("🔀", "arrow13", 3, "bắt chéo mũi tên nút xáo trộn bài bat cheo mui ten nut xao tron bai", "arrow button crossed", "arrow13 arrow button crossed bat cheo mui ten nut "),
    em!("⏬", "arrow14", 7, "kép mũi tên mũi tên kép nút xuống nhanh xuống kep mui ten mui ten kep", "arrow button double", "arrow14 arrow button double kep mui ten mui ten ke"),
    em!("⏩", "arrow15", 7, "kép mũi tên mũi tên kép nhanh nút tua đi nhanh phía trước tua đi kep mui ten mui ten kep", "arrow button double", "arrow15 arrow button double kep mui ten mui ten ke"),
    em!("⏪", "arrow16", 7, "kép mũi tên mũi tên kép nút tua lại nhanh tua lại kep mui ten mui ten kep", "arrow button double", "arrow16 arrow button double kep mui ten mui ten ke"),
    em!("⏫", "arrow17", 7, "kép mũi tên mũi tên kép nút lên nhanh kep mui ten mui ten kep", "arrow button double", "arrow17 arrow button double kep mui ten mui ten ke"),
    em!("🔽", "arrow18", 3, "đỏ mũi tên nút nút đi xuống xuống do mui ten nut", "arrow button down", "arrow18 arrow button down do mui ten nut nut di xu"),
    em!("⏮", "arrow19", 7, "bài trước cảnh trước mũi tên nút bài cuối cùng nút bài trước tam giác bai truoc canh truoc mui ten", "arrow button last", "arrow19 arrow button last bai truoc canh truoc mui"),
    em!("🔚", "arrow2", 3, "end mũi tên mũi tên end end mui ten mui ten end", "arrow end", "arrow2 arrow end end mui ten mui ten end end mui t"),
    em!("◀", "arrow20", 7, "mũi tên nút tua lại tam giác trái tua lại mui ten nut tua lai tam giac", "arrow button left", "arrow20 arrow button left mui ten nut tua lai tam "),
    em!("⏭", "arrow21", 7, "bài tiếp theo cảnh tiếp theo mũi tên nút bài tiếp theo tam giác bai tiep theo canh tiep theo mui ten", "arrow button next", "arrow21 arrow button next bai tiep theo canh tiep "),
    em!("⏯", "arrow22", 7, "bên phải mũi tên nút phát hoặc tạm dừng phát tạm dừng tam giác ben phai mui ten nut phat hoac tam dung", "arrow button pause", "arrow22 arrow button pause ben phai mui ten nut ph"),
    em!("▶", "arrow23", 7, "bên phải mũi tên nút phát phát tam giác ben phai mui ten nut phat", "arrow button play", "arrow23 arrow button play ben phai mui ten nut pha"),
    em!("🔼", "arrow24", 3, "đỏ mũi tên nút nút đi lên do mui ten nut", "arrow button red", "arrow24 arrow button red do mui ten nut nut di len"),
    em!("⬇", "arrow25", 3, "chính hướng mũi tên mũi tên xuống nam xuống chinh huong mui ten", "arrow cardinal direction", "arrow25 arrow cardinal direction chinh huong mui t"),
    em!("➡", "arrow26", 7, "chính đông hướng mũi tên mũi tên phải chinh dong huong", "arrow cardinal direction", "arrow26 arrow cardinal direction chinh dong huong "),
    em!("⬅", "arrow27", 3, "chiều hướng chính hướng tây mũi tên mũi tên trái tây chieu huong chinh huong tay", "arrow cardinal direction", "arrow27 arrow cardinal direction chieu huong chinh"),
    em!("⬆", "arrow28", 3, "bắc chính hướng mũi tên mũi tên lên bac chinh huong", "arrow cardinal direction", "arrow28 arrow cardinal direction bac chinh huong m"),
    em!("📩", "arrow29", 2, "email mũi tên phong bì phong bì với mũi tên thư đi email mui ten phong bi", "arrow communication down", "arrow29 arrow communication down email mui ten pho"),
    em!("🔃", "arrow3", 3, "chiều kim đồng hồ mũi tên mũi tên thẳng đứng theo chiều kim đồng hồ tải lại chieu kim dong ho mui ten mui ten thang dung theo chieu kim dong ho", "arrow arrows clockwise", "arrow3 arrow arrows clockwise chieu kim dong ho mu"),
    em!("⤵", "arrow30", 7, "mũi tên mũi tên phải cong xuống xuống mui ten mui ten phai cong xuong xuong", "arrow curving down", "arrow30 arrow curving down mui ten mui ten phai co"),
    em!("↩", "arrow31", 3, "mũi tên mũi tên phải cong sang trái mui ten mui ten phai cong sang trai", "arrow curving left", "arrow31 arrow curving left mui ten mui ten phai co"),
    em!("↪", "arrow32", 3, "mũi tên mũi tên trái cong sang phải mui ten mui ten trai cong sang phai", "arrow curving left", "arrow32 arrow curving left mui ten mui ten trai co"),
    em!("⤴", "arrow33", 7, "mũi tên mũi tên phải cong lên mui ten mui ten phai cong len", "arrow curving right", "arrow33 arrow curving right mui ten mui ten phai c"),
    em!("↙", "arrow34", 3, "hướng mũi tên mũi tên xuống bên trái nhiều hướng tây nam huong mui ten mui ten xuong ben trai", "arrow direction down-left", "arrow34 arrow direction down-left huong mui ten mu"),
    em!("↘", "arrow35", 3, "đông nam hướng mũi tên mũi tên xuống bên phải nhiều hướng dong nam huong mui ten", "arrow direction down-right", "arrow35 arrow direction down-right dong nam huong "),
    em!("↗", "arrow36", 3, "đông bắc hướng mũi tên mũi tên lên bên phải nhiều hướng dong bac huong mui ten", "arrow direction intercardinal", "arrow36 arrow direction intercardinal dong bac huo"),
    em!("↖", "arrow37", 3, "hướng mũi tên mũi tên lên bên trái nhiều hướng tây bắc huong mui ten mui ten len ben trai", "arrow direction intercardinal", "arrow37 arrow direction intercardinal huong mui te"),
    em!("▼", "arrow38", 7, "kín mũi tên tam giác tam giác hướng xuống xuống kin mui ten tam giac", "arrow down down-pointing", "arrow38 arrow down down-pointing kin mui ten tam g"),
    em!("↡", "arrow39", 3, "mũi tên hướng xuống hai đầu mui ten huong xuong hai dau", "arrow downwards headed", "arrow39 arrow downwards headed mui ten huong xuong"),
    em!("↧", "arrow4", 3, "mũi tên hướng xuống từ thanh mui ten huong xuong tu thanh", "arrow bar downwards", "arrow4 arrow bar downwards mui ten huong xuong tu "),
    em!("▲", "arrow40", 7, "kín lên mũi tên tam giác tam giác hướng lên kin len mui ten", "arrow filled triangle", "arrow40 arrow filled triangle kin len mui ten tam "),
    em!("↞", "arrow41", 3, "mũi tên trái hai đầu mui ten trai hai dau", "arrow headed leftwards", "arrow41 arrow headed leftwards mui ten trai hai da"),
    em!("↠", "arrow42", 3, "mũi tên phải hai đầu mui ten phai hai dau", "arrow headed rightwards", "arrow42 arrow headed rightwards mui ten phai hai d"),
    em!("↟", "arrow43", 3, "mũi tên hướng lên hai đầu mui ten huong len hai dau", "arrow headed two", "arrow43 arrow headed two mui ten huong len hai dau"),
    em!("🔝", "arrow44", 3, "lên mũi tên mũi tên top top len mui ten mui ten top", "arrow homie top", "arrow44 arrow homie top len mui ten mui ten top to"),
    em!("↔", "arrow45", 3, "mũi tên mũi tên hai chiều mũi tên hai hướng mũi tên trái phải mui ten mui ten hai chieu mui ten hai huong", "arrow left-right", "arrow45 arrow left-right mui ten mui ten hai chieu"),
    em!("↚", "arrow46", 3, "mũi tên trái có dấu gạch chéo mui ten trai co dau gach cheo", "arrow leftwards stroke", "arrow46 arrow leftwards stroke mui ten trai co dau"),
    em!("↢", "arrow47", 3, "mũi tên trái có đuôi mui ten trai co duoi", "arrow leftwards tail", "arrow47 arrow leftwards tail mui ten trai co duoi "),
    em!("↜", "arrow48", 3, "mũi tên sóng trái mui ten song trai", "arrow leftwards wave", "arrow48 arrow leftwards wave mui ten song trai mui"),
    em!("🔛", "arrow49", 3, "dấu mũi tên mũi tên on! on dau mui ten mui ten on!", "arrow mark on!", "arrow49 arrow mark on! dau mui ten mui ten on! on "),
    em!("↤", "arrow5", 3, "mũi tên trái từ thanh mui ten trai tu thanh", "arrow bar from", "arrow5 arrow bar from mui ten trai tu thanh mui te"),
    em!("↛", "arrow50", 3, "mũi tên phải có dấu gạch chéo mui ten phai co dau gach cheo", "arrow rightwards stroke", "arrow50 arrow rightwards stroke mui ten phai co da"),
    em!("↣", "arrow51", 3, "mũi tên phải có đuôi mui ten phai co duoi", "arrow rightwards tail", "arrow51 arrow rightwards tail mui ten phai co duoi"),
    em!("↝", "arrow52", 3, "mũi tên sóng phải mui ten song phai", "arrow rightwards wave", "arrow52 arrow rightwards wave mui ten song phai mu"),
    em!("↕", "arrow53", 3, "mũi tên mũi tên hai chiều mũi tên hai hướng mũi tên lên xuống mui ten mui ten hai chieu mui ten hai huong", "arrow up-down", "arrow53 arrow up-down mui ten mui ten hai chieu mu"),
    em!("↦", "arrow6", 3, "mũi tên phải từ thanh mui ten phai tu thanh", "arrow bar from", "arrow6 arrow bar from mui ten phai tu thanh mui te"),
    em!("↥", "arrow7", 3, "mũi tên hướng lên từ thanh mui ten huong len tu thanh", "arrow bar from", "arrow7 arrow bar from mui ten huong len tu thanh m"),
    em!("↨", "arrow8", 3, "mũi tên lên xuống có nét ngang mui ten len xuong co net ngang", "arrow base down", "arrow8 arrow base down mui ten len xuong co net ng"),
    em!("🔜", "arrow9", 3, "mũi tên mũi tên soon soon mui ten mui ten soon soon", "arrow brb omw", "arrow9 arrow brb omw mui ten mui ten soon soon mui"),
    em!("🎨", "art", 5, "bảng màu bảo tàng nghệ thuật vẽ bang mau bao tang nghe thuat", "art artist artsy", "art art artist artsy bang mau bao tang nghe thuat "),
    em!("🖼", "art2", 3, "bảo tàng khung nghệ thuật tranh tranh trong khung bao tang khung nghe thuat", "art frame framed", "art2 art frame framed bao tang khung nghe thuat tr"),
    em!("🚛", "articulated", 7, "di chuyển lái xe nối ô tô xe bán tải xe cộ xe tải di chuyen lai xe noi", "articulated car drive", "articulated articulated car drive di chuyen lai xe"),
    em!("🥋", "arts", 6, "đồng phục đồng phục võ thuật judo karate taekwondo thể thao võ thuật dong phuc dong phuc vo thuat judo", "arts judo karate", "arts arts judo karate dong phuc dong phuc vo thuat"),
    em!("⚱", "ashes", 1, "bình đựng di cốt bình đựng tro cốt cái chết tang lễ binh dung di cot binh dung tro cot cai chet", "ashes death funeral", "ashes ashes death funeral binh dung di cot binh du"),
    em!("🌏", "asia", 4, "châu á châu á-châu úc châu úc địa cầu thế giới thể hiện trái đất chau a chau a-chau uc chau uc", "asia asia-australia australia", "asia asia asia-australia australia chau a chau a-c"),
    em!("🥷", "assassin", 6, "ẩn chiến tranh đấu sĩ kẻ sát nhân kỹ năng người ninja tàng hình an chien tranh dau si", "assassin fight fighter", "assassin assassin fight fighter an chien tranh dau"),
    em!("✳", "asterisk", 7, "dấu hoa thị dấu hoa thị tám cánh dau hoa thi dau hoa thi tam canh", "* asterisk eight-spoked", "asterisk * asterisk eight-spoked dau hoa thi dau h"),
    em!("😮", "astonished", 1, "mặt mặt có miệng há miệng mở thông cảm mat mat co mieng ha mieng", "believe face forgot", "astonished believe face forgot mat mat co mieng ha"),
    em!("😲", "astonished2", 1, "hoàn toàn kinh ngạc mặt mặt kinh ngạc sốc hoan toan kinh ngac mat", "astonished cost face", "astonished2 astonished cost face hoan toan kinh ng"),
    em!("🌉", "at", 4, "cầu cây cầu về đêm đêm cau cay cau ve dem dem", "at bridge night", "at at bridge night cau cay cau ve dem dem cau cay "),
    em!("🌆", "at2", 4, "buổi tối hoàng hôn khung cảnh thành phố lúc chạng vạng mặt trời lặn phong cảnh thành phố buoi toi hoang hon khung canh thanh pho luc chang vang", "at building city", "at2 at building city buoi toi hoang hon khung canh"),
    em!("🫵", "at3", 7, "bạn ngón trỏ chỉ vào người xem trỏ ban ngon tro chi vao nguoi xem tro", "at finger hand", "at3 at finger hand ban ngon tro chi vao nguoi xem "),
    em!("⚛", "atheist", 1, "biểu tượng nguyên tử người vô thần nguyên tử bieu tuong nguyen tu nguoi vo than nguyen tu", "atheist atom symbol", "atheist atheist atom symbol bieu tuong nguyen tu n"),
    em!("⛹", "athletic", 1, "bóng rổ cầu thủ bóng rổ ném sọt rổ người chơi bóng nhồi bóng quả bóng vận động viên vô địch bong ro cau thu bong ro nem sot ro", "athletic ball basketball", "athletic athletic ball basketball bong ro cau thu "),
    em!("👟", "athletic2", 2, "giày giày chạy giày chạy bộ giày đế mềm quần áo thể thao giay giay chay giay chay bo", "athletic clothes clothing", "athletic2 athletic clothes clothing giay giay chay"),
    em!("🤾", "athletics", 6, "bắt bóng bóng bóng ném lốp bóng ném bóng người chơi bóng ném phát bóng thể thao vận động viên vận động viên bóng ném bat bong bong bong nem", "athletics ball catch", "athletics athletics ball catch bat bong bong bong "),
    em!("🎽", "athletics2", 5, "áo chạy bộ áo sơ mi chạy bộ khăn quàng vai vận động viên ao chay bo ao so mi chay bo", "athletics running sash", "athletics2 athletics running sash ao chay bo ao so"),
    em!("🏧", "atm", 5, "atm ký hiệu atm máy rút tiền ngân hàng tự động atm ky hieu atm may rut tien", "atm automated bank", "atm atm automated bank atm ky hieu atm may rut tie"),
    em!("🧲", "attraction", 6, "âm dương chữ u móng ngựa nam châm sức hút từ tính am duong chu u mong ngua", "attraction horseshoe magnet", "attraction attraction horseshoe magnet am duong ch"),
    em!("🍆", "aubergine", 5, "cà tím rau thực vật ca tim rau thuc vat", "aubergine eggplant vegetable", "aubergine aubergine eggplant vegetable ca tim rau "),
    em!("🛺", "auto", 7, "túc túc tuk tuk xe lam tuc tuc tuk tuk xe lam", "auto rickshaw tuk", "auto auto rickshaw tuk tuc tuc tuk tuk xe lam tuc "),
    em!("🚘", "automobile", 7, "đang tới ô tô ô tô đang tới xe hơi dang toi o to o to dang toi", "automobile car cars", "automobile automobile car cars dang toi o to o to "),
    em!("🚗", "automobile2", 7, "ô tô xe cộ o to xe co", "automobile car driving", "automobile2 automobile car driving o to xe co o to"),
    em!("🛻", "automobile3", 7, "nhận hàng ô tô vận tải xe bán tải xe tải nhan hang o to van tai", "automobile car flatbed", "automobile3 automobile car flatbed nhan hang o to "),
    em!("🥮", "autumn", 6, "bánh bánh trung thu lễ hội mặt trăng mùa thu banh banh trung thu le hoi", "autumn cake festival", "autumn autumn cake festival banh banh trung thu le"),
    em!("🍂", "autumn2", 5, "lá rụng thực vật la rung thuc vat", "autumn fall fallen", "autumn2 autumn fall fallen la rung thuc vat la run"),
    em!("🛘", "avalanche", 7, "đá động đất lở đất nguy hiểm núi thảm họa tuyết lở da dong dat lo dat", "avalanche danger disaster", "avalanche avalanche danger disaster da dong dat lo"),
    em!("🥑", "avocado", 6, "hoa quả quả bơ thức ăn hoa qua qua bo thuc an", "avocado food fruit", "avocado avocado food fruit hoa qua qua bo thuc an "),
    em!("🎖", "award", 5, "huân chương quân đội huy chương lễ kỷ niệm quân sự huan chuong quan doi huy chuong le ky niem", "award celebration medal", "award award celebration medal huan chuong quan doi"),
    em!("🏅", "award2", 5, "chiến thắng huy chương huy chương thể thao huy chương vàng vô địch chien thang huy chuong huy chuong the thao", "award gold medal", "award2 award gold medal chien thang huy chuong huy"),
    em!("💨", "away", 2, "chạy chớp nhoáng hài hước lao lao đi chay chop nhoang hai huoc", "away cloud comic", "away away cloud comic chay chop nhoang hai huoc la"),
    em!("😃", "awesome", 1, "cười há to mặt mặt cười mắt mở to miệng cuoi ha to mat", "awesome big eyes", "awesome awesome big eyes cuoi ha to mat mat cuoi m"),
    em!("😛", "awesome2", 1, "lưỡi mặt mặt lè lưỡi luoi mat mat le luoi", "awesome cool face", "awesome2 awesome cool face luoi mat mat le luoi lu"),
    em!("😞", "awful", 1, "mặt mặt thất vọng thất vọng mat mat that vong that vong", "awful blame dejected", "awful awful blame dejected mat mat that vong that "),
    em!("😔", "awful2", 1, "mặt mặt trầm ngâm thất vọng trầm ngâm mat mat tram ngam that vong", "awful bored dejected", "awful2 awful bored dejected mat mat tram ngam that"),
    em!("😬", "awk", 1, "mặt mặt nhăn nhó nhăn nhó mat mat nhan nho nhan nho", "awk awkward dentist", "awk awk awkward dentist mat mat nhan nho nhan nho "),
    em!("😐", "awkward", 1, "mặt mặt ngây ra bất động mặt trung lập trung lập mat mat ngay ra bat dong mat trung lap", "awkward blank deadpan", "awkward awkward blank deadpan mat mat ngay ra bat "),
    em!("😶", "awkward2", 1, "ít nói mặt mặt không có miệng miệng yên lặng it noi mat mat khong co mieng", "awkward blank expressionless", "awkward2 awkward blank expressionless it noi mat m"),
    em!("😑", "awkward3", 1, "không diễn cảm mặt mặt vô cảm thản nhiên vô cảm khong dien cam mat mat vo cam", "awkward dead expressionless", "awkward3 awkward dead expressionless khong dien ca"),
    em!("🪓", "ax", 7, "bổ bổ đôi chặt chém gỗ rìu rìu nhỏ bo bo doi chat", "ax axe chop", "ax ax axe chop bo bo doi chat chem go riu riu nho "),
    em!("🍼", "babies", 5, "bình em bé mới sinh sinh sữa trẻ sơ sinh uống binh em be moi sinh", "babies baby birth", "babies babies baby birth binh em be moi sinh sinh "),
    em!("👶", "babies2", 2, "trẻ con trẻ em trẻ sơ sinh tre con tre em tre so sinh", "babies baby children", "babies2 babies baby children tre con tre em tre so"),
    em!("🪆", "babooshka", 7, "babooshka baboushka babushka búp bê búp bê lồng búp bê matryoshka lồng nhau nước nga babooshka baboushka babushka", "babooshka baboushka babushka", "babooshka babooshka baboushka babushka babooshka b"),
    em!("🤱", "baby", 6, "cho bú cho con bú em bé nuôi con bằng sữa mẹ vú cho bu cho con bu em be", "baby breast breast-feeding", "baby baby breast breast-feeding cho bu cho con bu "),
    em!("🚼", "baby2", 7, "biểu tượng trẻ em thay đồ trẻ em bieu tuong tre em thay do tre em", "baby changing symbol", "baby2 baby changing symbol bieu tuong tre em thay "),
    em!("🤚", "back", 6, "giơ lên mu bàn tay mu bàn tay giơ lên gio len mu ban tay mu ban tay gio len", "back backhand hand", "back back backhand hand gio len mu ban tay mu ban "),
    em!("🚪", "back2", 7, "cửa cửa sau cửa trước cua cua sau cua truoc", "back closet door", "back2 back closet door cua cua sau cua truoc cua c"),
    em!("👇", "backhand", 7, "mu bàn tay ngón tay ngón trỏ ngón trỏ trái chỉ xuống tay trỏ mu ban tay ngon tay ngon tro", "backhand down finger", "backhand backhand down finger mu ban tay ngon tay "),
    em!("👈", "backhand2", 7, "chỉ mu bàn tay ngón tay ngón trỏ ngón trỏ trái chỉ sang trái tay chi mu ban tay ngon tay", "backhand finger hand", "backhand2 backhand finger hand chi mu ban tay ngon"),
    em!("👉", "backhand3", 7, "chỉ mu bàn tay ngón tay ngón trỏ ngón trỏ trái chỉ sang phải tay chi mu ban tay ngon tay", "backhand finger hand", "backhand3 backhand finger hand chi mu ban tay ngon"),
    em!("👆", "backhand4", 7, "chỉ lên ngón tay ngón trỏ trái chỉ lên tay tay trái chi len ngon tay", "backhand finger hand", "backhand4 backhand finger hand chi len ngon tay ng"),
    em!("🎒", "backpack", 5, "ba lô đi học cặp trường túi ba lo di hoc cap truong", "backpack backpacking bag", "backpack backpack backpacking bag ba lo di hoc cap"),
    em!("🥾", "backpacking", 6, "cắm trại đi bộ đường dài du lịch bụi giày leo núi giày ống cam trai di bo duong dai du lich bui", "backpacking boot brown", "backpacking backpacking boot brown cam trai di bo "),
    em!("🥓", "bacon", 6, "thịt thịt xông khói thức ăn thit thit xong khoi thuc an", "bacon breakfast food", "bacon bacon breakfast food thit thit xong khoi thu"),
    em!("🧫", "bacteria", 6, "đĩa petri nhà sinh vật học nuôi cấy phòng thí nghiệm sinh vật học vi khuẩn dia petri nha sinh vat hoc nuoi cay", "bacteria biologist biology", "bacteria bacteria biologist biology dia petri nha "),
    em!("🦹", "bad", 6, "ác độc ác người nhân vật phản diện nhân vật siêu phản diện siêu năng lực tội phạm xấu xa ac doc ac nguoi", "bad criminal evil", "bad bad criminal evil ac doc ac nguoi nhan vat pha"),
    em!("📛", "badge", 2, "tên thẻ ten the", "badge name", "badge badge name ten the ten the"),
    em!("🏸", "badminton", 5, "cầu lông kỹ thuật ghi trái cầu lông trò chơi vợt cau long ky thuat ghi trai cau long", "badminton birdie game", "badminton badminton birdie game cau long ky thuat "),
    em!("😚", "bae", 1, "hôn mắt mặt nhắm hon mat mat", "143 bae blush", "bae 143 bae blush hon mat mat nham hon mat mat"),
    em!("👬", "bae2", 2, "cặp đôi cặp đôi đồng tính nam cặp song sinh hai người đàn ông nắm tay hai người đàn ông nắm tay nhau hoàng đạo người đàn ông song tử cap doi cap doi dong tinh nam cap song sinh", "bae bestie bff", "bae2 bae bestie bff cap doi cap doi dong tinh nam "),
    em!("👭", "bae3", 2, "bạn tốt nhất cặp đôi cặp đôi đồng tính nữ hai người phụ nữ nắm tay phụ nữ tay ban tot nhat cap doi cap doi dong tinh nu", "bae bestie bff", "bae3 bae bestie bff ban tot nhat cap doi cap doi d"),
    em!("👫", "bae4", 2, "cầm cặp đôi đàn ông nắm tay người đàn ông và phụ nữ nắm tay phụ nữ tay cam cap doi dan ong", "bae bestie bff", "bae4 bae bestie bff cam cap doi dan ong nam tay ng"),
    em!("🛍", "bag", 7, "khách sạn mua sắm túi túi mua sắm khach san mua sam tui", "bag bags hotel", "bag bag bags hotel khach san mua sam tui tui mua s"),
    em!("💰", "bag2", 2, "đô la tiền túi do la tien tui", "bag bank bet", "bag2 bag bank bet do la tien tui do la tien tui"),
    em!("👝", "bag3", 2, "quần áo túi túi cắp nách túi nhỏ quan ao tui tui cap nach", "bag clothes clothing", "bag3 bag clothes clothing quan ao tui tui cap nach"),
    em!("👜", "bag4", 2, "mua sắm quần áo túi túi xách ví mua sam quan ao tui", "bag clothes clothing", "bag4 bag clothes clothing mua sam quan ao tui tui "),
    em!("🧳", "bag5", 6, "đóng gói du lịch hành lý vali kéo dong goi du lich hanh ly", "bag luggage packing", "bag5 bag luggage packing dong goi du lich hanh ly "),
    em!("🥯", "bagel", 6, "bánh mỳ vòng bánh vòng bữa sáng phết tiệm bánh banh my vong banh vong bua sang", "bagel bakery bread", "bagel bagel bakery bread banh my vong banh vong bu"),
    em!("🛅", "baggage", 7, "hành lý hành lý bỏ quên tủ khóa hanh ly hanh ly bo quen tu khoa", "baggage case left", "baggage baggage case left hanh ly hanh ly bo quen "),
    em!("🫩", "bags", 7, "buồn ngủ kiệt sức mặt có túi mắt mệt mỏi buon ngu kiet suc mat co tui mat", "bags bored exhausted", "bags bags bored exhausted buon ngu kiet suc mat co"),
    em!("🥖", "baguette", 6, "bánh mì que bánh mỳ pháp thức ăn banh mi que banh my phap", "baguette bread food", "baguette baguette bread food banh mi que banh my p"),
    em!("🪤", "bait", 7, "bẫy bẩy bẫy chuột mồi pho mát bay bay bay chuot", "bait cheese lure", "bait bait cheese lure bay bay bay chuot moi pho ma"),
    em!("🧁", "bakery", 6, "bánh ngọt bánh nướng nhỏ ngọt tiệm bánh tráng miệng banh ngot banh nuong nho ngot", "bakery cupcake dessert", "bakery bakery cupcake dessert banh ngot banh nuong"),
    em!("♎", "balance", 1, "cân cân đối công bằng cung hoàng đạo lá số tử vi thiên bình can can doi cong bang", "balance horoscope justice", "balance balance horoscope justice can can doi cong"),
    em!("⚖", "balance2", 1, "cân cân thăng bằng công lý cung hoàng đạo thăng bằng thiên bình can can thang bang cong ly", "balance justice libra", "balance2 balance justice libra can can thang bang "),
    em!("🦲", "bald", 6, "cạo nhẵn hóa trị hói không có tóc trụi tóc cao nhan hoa tri hoi", "bald chemotherapy hair", "bald bald chemotherapy hair cao nhan hoa tri hoi k"),
    em!("⚾", "ball", 1, "bóng chày quả bóng thể thao bong chay qua bong the thao", "ball baseball sport", "ball ball baseball sport bong chay qua bong the th"),
    em!("🪩", "ball10", 7, "buổi tiệc disco khiêu vũ long lanh quả cầu gương sàn nhảy buoi tiec disco khieu vu", "ball dance disco", "ball10 ball dance disco buoi tiec disco khieu vu l"),
    em!("🏑", "ball11", 5, "cây gậy khúc côn cầu trên cỏ quả bóng sân trò chơi cay gay khuc con cau tren co qua bong", "ball field game", "ball11 ball field game cay gay khuc con cau tren c"),
    em!("🍙", "ball12", 5, "cơm cơm nắm nhật bản com com nam nhat ban", "ball food japanese", "ball12 ball food japanese com com nam nhat ban com"),
    em!("⚽", "ball13", 1, "bóng đá quả bóng thể thao thể thao vua túc cầu bong da qua bong the thao", "ball football futbol", "ball13 ball football futbol bong da qua bong the t"),
    em!("🏉", "ball14", 5, "bóng bầu dục bóng đá quả bóng thể thao bong bau duc bong da qua bong", "ball football rugby", "ball14 ball football rugby bong bau duc bong da qu"),
    em!("🏐", "ball15", 5, "bóng chuyền quả bóng trò chơi bong chuyen qua bong tro choi", "ball game volleyball", "ball15 ball game volleyball bong chuyen qua bong t"),
    em!("🥎", "ball16", 6, "bao tay bóng bóng mềm ném bóng dưới vai thể thao bao tay bong bong mem", "ball glove softball", "ball16 ball glove softball bao tay bong bong mem n"),
    em!("🥍", "ball17", 6, "bóng bóng vợt gậy gôn thể thao bong bong vot gay", "ball goal lacrosse", "ball17 ball goal lacrosse bong bong vot gay gon th"),
    em!("🎾", "ball18", 5, "cái vợt quả bóng quần vợt cai vot qua bong quan vot", "ball racquet sport", "ball18 ball racquet sport cai vot qua bong quan vo"),
    em!("🏀", "ball2", 5, "bóng rổ quả bóng thể thao vòng bong ro qua bong the thao", "ball basketball hoop", "ball2 ball basketball hoop bong ro qua bong the th"),
    em!("🏏", "ball3", 5, "gậy đánh bóng quả bóng trò chơi trò chơi cricket gay danh bong qua bong tro choi", "ball bat cricket", "ball3 ball bat cricket gay danh bong qua bong tro "),
    em!("🏓", "ball4", 5, "bóng bàn gậy quả bóng trò chơi vợt đánh bóng bong ban gay qua bong", "ball bat game", "ball4 ball bat game bong ban gay qua bong tro choi"),
    em!("🏌", "ball5", 5, "bóng golf gạt bóng golf gôn người chơi golf người chơi gôn pga quả bóng sân tập gôn bong golf gat bong golf", "ball birdie caddy", "ball5 ball birdie caddy bong golf gat bong golf go"),
    em!("🎳", "ball6", 5, "bowling quả bóng trò chơi bowling qua bong tro choi", "ball bowling game", "ball6 ball bowling game bowling qua bong tro choi "),
    em!("🎊", "ball7", 5, "bóng hoa giấy bữa tiệc lễ kỷ niệm quả bóng bong hoa giay bua tiec le ky niem", "ball celebrate celebration", "ball7 ball celebrate celebration bong hoa giay bua"),
    em!("🧶", "ball8", 6, "cuộn cuộn len đan đan bằng kim móc sợi cuon cuon len dan", "ball crochet knit", "ball8 ball crochet knit cuon cuon len dan dan bang"),
    em!("🔮", "ball9", 3, "dụng cụ giả tưởng pha lê quả bóng quả cầu pha lê truyện cổ tích vận may dung cu gia tuong pha le", "ball crystal fairy", "ball9 ball crystal fairy dung cu gia tuong pha le "),
    em!("🥿", "ballet", 6, "giày bệt giày búp bê giày đi trong nhà giày lười giay bet giay bup be giay di trong nha", "ballet comfy flat", "ballet ballet comfy flat giay bet giay bup be giay"),
    em!("🩰", "ballet2", 7, "balê giày múa balê múa bale giay mua bale mua", "ballet dance shoes", "ballet2 ballet dance shoes bale giay mua bale mua "),
    em!("🎈", "balloon", 5, "bóng bay lễ kỷ niệm sinh nhật bong bay le ky niem sinh nhat", "balloon birthday celebrate", "balloon balloon birthday celebrate bong bay le ky "),
    em!("💭", "balloon2", 2, "bong bóng bong bóng suy nghĩ hài hước khí cầu nghĩ bong bong bong bong suy nghi hai huoc", "balloon bubble cartoon", "balloon2 balloon bubble cartoon bong bong bong bon"),
    em!("💬", "balloon3", 2, "bài diễn văn bóng bong bóng bong bóng lời nói hài hước thoại bai dien van bong bong bong", "balloon bubble comic", "balloon3 balloon bubble comic bai dien van bong bo"),
    em!("🗨", "balloon4", 3, "bài diễn văn bong bóng lời nói trái thoại bai dien van bong bong loi noi trai thoai", "balloon bubble dialog", "balloon4 balloon bubble dialog bai dien van bong b"),
    em!("🗳", "ballot", 3, "hòm phiếu với lá phiếu lá phiếu thùng phiếu hom phieu voi la phieu la phieu thung phieu", "ballot box", "ballot ballot box hom phieu voi la phieu la phieu "),
    em!("☑", "ballot2", 1, "✓ chọn dấu tích hoàn thành hộp hộp kiểm có dấu chọn ✓ chon dau tich", "✓ ballot box", "ballot2 ✓ ballot box ✓ chon dau tich hoan than"),
    em!("🖊", "ballpoint", 3, "bút bút bi but but bi", "ballpoint pen", "ballpoint ballpoint pen but but bi but but bi"),
    em!("🎍", "bamboo", 5, "cây thông cây tre kiểu nhật bản lễ kỷ niệm trang trí cây thông cay thong cay tre kieu nhat ban", "bamboo celebration decoration", "bamboo bamboo celebration decoration cay thong cay"),
    em!("🍌", "banana", 5, "chuối hoa quả kali chuoi hoa qua kali", "banana fruit potassium", "banana banana fruit potassium chuoi hoa qua kali c"),
    em!("🪈", "band", 7, "âm nhạc ban nhạc ban nhạc diễu hành dàn nhạc giao hưởng máy ghi âm nhạc nhạc cụ nhạc cụ hơi bằng gỗ ống sáo ống tiêu sáo am nhac ban nhac ban nhac dieu hanh", "band fife flautist", "band band fife flautist am nhac ban nhac ban nhac "),
    em!("🤕", "bandage", 6, "băng đau mặt mặt đeo băng đầu vết thương bang dau mat", "bandage face head-bandage", "bandage bandage face head-bandage bang dau mat mat"),
    em!("🧕", "bandana", 6, "hijab khăn trùm đầu khăn vuông người phụ nữ quàng khăn trùm đầu tichel hijab khan trum dau khan vuong", "bandana head headscarf", "bandana bandana head headscarf hijab khan trum dau"),
    em!("❕", "bang", 7, "cảm thán chấm chấm than dấu dấu chấm than màu trắng mờ cam than cham cham than", "! bang exclamation", "bang ! bang exclamation cam than cham cham than da"),
    em!("❗", "bang2", 7, "! cảm thán chấm chấm than dấu dấu chấm than dấu chấm than đỏ ! cam than cham", "! bang exclamation", "bang2 ! bang exclamation ! cam than cham cham than"),
    em!("❣", "bang3", 7, "cảm thán chấm câu dấu dấu chấm than hình trái tim đậm cam than cham cau dau", "bang exclamation heart", "bang3 bang exclamation heart cam than cham cau dau"),
    em!("‼", "bangbang", 7, "chấm câu chấm than dấu hai dấu chấm than cham cau cham than dau", "! !! bangbang", "bangbang ! !! bangbang cham cau cham than dau hai "),
    em!("🪕", "banjo", 7, "âm nhạc có dây đàn đàn banjo am nhac co day dan", "banjo music stringed", "banjo banjo music stringed am nhac co day dan dan "),
    em!("💶", "bank", 2, "euro hoá đơn tiền tiền giấy tiền giấy euro tiền tệ euro hoa don tien", "100 bank banknote", "bank 100 bank banknote euro hoa don tien tien giay"),
    em!("💷", "bank2", 2, "bảng hoá đơn tiền tiền giấy tiền giấy bảng tiền tệ bang hoa don tien", "bank banknote bill", "bank2 bank banknote bill bang hoa don tien tien gi"),
    em!("💸", "bank3", 2, "bay cánh đô la tiền có cánh tiền giấy bay canh do la", "bank banknote bill", "bank3 bank banknote bill bay canh do la tien co ca"),
    em!("💵", "bank4", 2, "đô la hoá đơn tiền tiền giấy tiền giấy đô la tiền tệ do la hoa don tien", "bank banknote bill", "bank4 bank banknote bill do la hoa don tien tien g"),
    em!("💴", "bank5", 2, "hoá đơn tiền tiền giấy tiền giấy yên tiền tệ yên hoa don tien tien giay", "bank banknote bill", "bank5 bank banknote bill hoa don tien tien giay ti"),
    em!("🏦", "bank6", 5, "ngân hàng tòa nhà ngan hang toa nha", "bank building", "bank6 bank building ngan hang toa nha ngan hang to"),
    em!("💳", "bank7", 2, "ngân hàng thanh toán thẻ thẻ tín dụng tiền tín dụng ngan hang thanh toan the", "bank card cash", "bank7 bank card cash ngan hang thanh toan the the "),
    em!("💹", "bank8", 2, "biểu đồ biểu đồ đồng yên tăng tăng tiền yên bieu do bieu do dong yen tang tang", "bank chart currency", "bank8 bank chart currency bieu do bieu do dong yen"),
    em!("💱", "bank9", 2, "đổi tiền ngân hàng tiền tiền tệ doi tien ngan hang tien", "bank currency exchange", "bank9 bank currency exchange doi tien ngan hang ti"),
    em!("🎋", "banner", 5, "biểu ngữ cây cây tanabata kiểu nhật bản lễ kỷ niệm bieu ngu cay cay tanabata", "banner celebration japanese", "banner banner celebration japanese bieu ngu cay ca"),
    em!("🧼", "bar", 6, "bánh tắm vệ sinh xà phòng xà phòng bánh xát xà phòng banh tam ve sinh", "bar bathing clean", "bar bar bathing clean banh tam ve sinh xa phong xa"),
    em!("🍶", "bar2", 5, "chai cốc đồ uống quán ba rượu sake uống chai coc do uong", "bar beverage bottle", "bar2 bar beverage bottle chai coc do uong quan ba "),
    em!("🍾", "bar3", 5, "bật ra chai chai rượu với nút gỗ bật ra đồ uống nút gỗ quán bar bat ra chai chai ruou voi nut go bat ra", "bar bottle cork", "bar3 bar bottle cork bat ra chai chai ruou voi nut"),
    em!("⏸", "bar4", 7, "dọc kép nút tạm dừng tạm dừng thanh doc kep nut tam dung", "bar button double", "bar4 bar button double doc kep nut tam dung tam du"),
    em!("🍫", "bar5", 5, "món tráng miệng ngọt sô cô la thanh thanh sô cô la mon trang mieng ngot so co la", "bar candy chocolate", "bar5 bar candy chocolate mon trang mieng ngot so c"),
    em!("📊", "bar6", 2, "biểu đồ biểu đồ thanh đồ thị thanh bieu do bieu do thanh do thi", "bar chart data", "bar6 bar chart data bieu do bieu do thanh do thi t"),
    em!("🏮", "bar7", 5, "đèn đèn lồng đèn lồng giấy màu đỏ đỏ quán bar den den long den long giay mau do", "bar lantern light", "bar7 bar lantern light den den long den long giay "),
    em!("🏋", "barbell", 5, "cử tạ nâng tạ người cử tạ người nâng tập luyện tập thể dục thanh tạ thể hình trọng lượng vận động viên cử tạ cu ta nang ta nguoi cu ta", "barbell bodybuilder deadlift", "barbell barbell bodybuilder deadlift cu ta nang ta"),
    em!("💇", "barber", 2, "cắt tóc làm đẹp người được cắt tóc phong cách salon thợ cắt tóc tỉa tóc tiệm tiệm cắt tóc vẻ đẹp cat toc lam dep nguoi duoc cat toc", "barber beauty chop", "barber barber beauty chop cat toc lam dep nguoi du"),
    em!("💈", "barber2", 2, "biển hiệu của thợ cắt tóc cắt tóc cột thợ cắt tóc bien hieu cua tho cat toc cat toc cot", "barber cut fresh", "barber2 barber cut fresh bien hieu cua tho cat toc"),
    em!("🪾", "bare", 7, "cằn cỗi cây cây chết gỗ hạn hán mùa đông nhánh cây thân cây trần trụi lá can coi cay cay chet", "bare barren branches", "bare bare barren branches can coi cay cay chet go "),
    em!("👣", "barefoot", 2, "các dấu chân chân trần dấu chân in dấu quần áo cac dau chan chan tran dau chan", "barefoot clothing footprint", "barefoot barefoot clothing footprint cac dau chan "),
    em!("🤮", "barf", 6, "mặt nôn mửa nôn mửa ốm mat non mua non mua om", "barf ew face", "barf barf ew face mat non mua non mua om mat non m"),
    em!("🉐", "bargain", 7, "“mặc cả” chữ tượng hình nút tiếng nhật “mặc cả” tiếng nhật “mac ca” chu tuong hinh nut tieng nhat “mac ca”", "bargain button ideograph", "bargain bargain button ideograph “mac ca” chu "),
    em!("🍯", "barrel", 5, "hũ hũ mật ong mật ong ngọt hu hu mat ong mat ong", "barrel bear food", "barrel barrel bear food hu hu mat ong mat ong ngot"),
    em!("🚧", "barrier", 7, "công trường rào chắn cong truong rao chan", "barrier construction", "barrier barrier construction cong truong rao chan "),
    em!("🧢", "baseball", 6, "mũ mũ bóng chày mũ lưỡi trai mu mu bong chay mu luoi trai", "baseball bent billed", "baseball baseball bent billed mu mu bong chay mu l"),
    em!("🧺", "basket", 6, "cái giỏ dã ngoại giặt ủi trồng trọt cai gio da ngoai giat ui", "basket farming laundry", "basket basket farming laundry cai gio da ngoai gia"),
    em!("🛁", "bath", 7, "bồn tắm tắm bon tam tam", "bath bathtub", "bath bath bathtub bon tam tam bon tam tam"),
    em!("🛀", "bath2", 7, "bồn tắm người đang tắm bồn tắm bon tam nguoi dang tam bon tam", "bath bathtub person", "bath2 bath bathtub person bon tam nguoi dang tam b"),
    em!("👙", "bathing", 2, "áo tắm hai mảnh bể bơi bơi quần áo ao tam hai manh be boi boi", "bathing beach bikini", "bathing bathing beach bikini ao tam hai manh be bo"),
    em!("🩲", "bathing2", 7, "bộ đồ bơi bộ đồ tắm một mảnh quần lót bo do boi bo do tam mot manh", "bathing briefs one-piece", "bathing2 bathing briefs one-piece bo do boi bo do "),
    em!("🩱", "bathing3", 7, "áo tắm một mảnh bộ áo tắm ao tam mot manh bo ao tam", "bathing one-piece suit", "bathing3 bathing one-piece suit ao tam mot manh bo"),
    em!("🩳", "bathing4", 7, "bộ đồ tắm quần bơi quần dài quần lót quần soóc bo do tam quan boi quan dai", "bathing pants shorts", "bathing4 bathing pants shorts bo do tam quan boi q"),
    em!("🪥", "bathroom", 7, "bàn chải bàn chải răng nha khoa phòng tắm răng sạch sẽ vệ sinh ban chai ban chai rang nha khoa", "bathroom brush clean", "bathroom bathroom brush clean ban chai ban chai ra"),
    em!("🚾", "bathroom2", 7, "nhà vệ sinh nước phòng vệ sinh wc wc nha ve sinh nuoc phong ve sinh", "bathroom closet lavatory", "bathroom2 bathroom closet lavatory nha ve sinh nuo"),
    em!("🚹", "bathroom3", 7, "nam nhà vệ sinh nhà vệ sinh nam phòng vệ sinh wc nam nha ve sinh nha ve sinh nam", "bathroom lavatory man", "bathroom3 bathroom lavatory man nam nha ve sinh nh"),
    em!("🚺", "bathroom4", 7, "nhà vệ sinh nhà vệ sinh nữ nữ phòng vệ sinh wc nha ve sinh nha ve sinh nu nu", "bathroom lavatory restroom", "bathroom4 bathroom lavatory restroom nha ve sinh n"),
    em!("🚻", "bathroom5", 7, "nhà vệ sinh phòng vệ sinh wc nha ve sinh phong ve sinh wc", "bathroom lavatory restroom", "bathroom5 bathroom lavatory restroom nha ve sinh p"),
    em!("🚽", "bathroom6", 7, "bệ xí bồn cầu be xi bon cau", "bathroom toilet", "bathroom6 bathroom toilet be xi bon cau be xi bon "),
    em!("🔋", "battery", 3, "pin pin", "battery", "battery battery pin pin"),
    em!("🪫", "battery2", 7, "điện tử năng lượng thấp pin yếu dien tu nang luong thap pin yeu", "battery drained electronic", "battery2 battery drained electronic dien tu nang l"),
    em!("😭", "bawling", 1, "buồn khóc mặt mặt khóc to nước mắt thổn thức buon khoc mat", "bawling cry crying", "bawling bawling cry crying buon khoc mat mat khoc "),
    em!("🎂", "bday", 5, "bánh bánh sinh nhật lễ kỷ niệm món tráng miệng ngọt sinh nhật tráng miệng banh banh sinh nhat le ky niem", "bday birthday cake", "bday bday birthday cake banh banh sinh nhat le ky "),
    em!("🥳", "bday2", 6, "buổi tiệc hào hứng lễ kỷ niệm mặt tiệc tùng mũ sinh nhật sừng tiệc tùng buoi tiec hao hung le ky niem", "bday birthday celebrate", "bday2 bday birthday celebrate buoi tiec hao hung l"),
    em!("🌞", "beach", 4, "bãi biển mặt mặt trời mặt trời có hình mặt người sáng thời tiết bai bien mat mat troi", "beach bright day", "beach beach bright day bai bien mat mat troi mat t"),
    em!("🩴", "beach2", 7, "dép dép đi biển dép lê dép xỏ ngón zōri dep dep di bien dep le", "beach flip flop", "beach2 beach flip flop dep dep di bien dep le dep "),
    em!("🏄", "beach3", 5, "bãi biển biển lướt sóng người lướt sóng sóng thể thao vận động viên lướt sóng bai bien bien luot song", "beach ocean person", "beach3 beach ocean person bai bien bien luot song "),
    em!("🌴", "beach4", 4, "cây cây cọ cay cay co", "beach palm plant", "beach4 beach palm plant cay cay co cay cay co"),
    em!("🏖", "beach5", 5, "bãi biển bãi biển với chiếc ô ô bai bien bai bien voi chiec o o", "beach umbrella", "beach5 beach umbrella bai bien bai bien voi chiec "),
    em!("🛙", "beacon", 7, "ánh sáng biển đèn biển điều hướng giác ngộ hàng hải hướng dẫn hy vọng tín hiệu anh sang bien den bien", "beacon enlightenment guidance", "beacon beacon enlightenment guidance anh sang bien"),
    em!("📿", "beads", 2, "hạt lời cầu nguyện quần áo tôn giáo tràng hạt vòng cổ hat loi cau nguyen quan ao", "beads clothing necklace", "beads beads clothing necklace hat loi cau nguyen q"),
    em!("😁", "beaming", 1, "cười cười nhe răng và mắt cười mắt mặt cuoi cuoi nhe rang va mat cuoi mat", "beaming eye eyes", "beaming beaming eye eyes cuoi cuoi nhe rang va mat"),
    em!("🫛", "beans", 7, "đậu đậu hà lan đậu nành quả đậu rau vỏ dau dau ha lan dau nanh", "beans beanstalk edamame", "beans beans beanstalk edamame dau dau ha lan dau n"),
    em!("🫘", "beans2", 7, "cây họ đậu hạt đậu thận thức ăn cay ho dau hat dau than", "beans food kidney", "beans2 beans food kidney cay ho dau hat dau than t"),
    em!("🧸", "bear", 6, "đồ chơi gấu bông nhồi bông vải lông do choi gau bong nhoi bong", "bear plaything plush", "bear bear plaything plush do choi gau bong nhoi bo"),
    em!("🧔", "beard", 6, "người người đàn ông có râu râu nguoi nguoi dan ong co rau rau", "beard bearded person", "beard beard bearded person nguoi nguoi dan ong co "),
    em!("⛎", "bearer", 1, "con rắn cung hoàng đạo người mang rắn xà phu con ran cung hoang dao nguoi mang", "bearer ophiuchus serpent", "bearer bearer ophiuchus serpent con ran cung hoang"),
    em!("🪘", "beat", 7, "conga đập nhạc cụ nhịp trống trống dài conga dap nhac cu", "beat conga drum", "beat beat conga drum conga dap nhac cu nhip trong "),
    em!("💓", "beating", 2, "dao động đập nhịp tim trái tim đang đập dao dong dap nhip tim", "143 beating cardio", "beating 143 beating cardio dao dong dap nhip tim t"),
    em!("🪷", "beauty", 7, "ấn độ ấn độ giáo hoa hoa sen phật giáo sự tinh khiết việt nam an do an do giao hoa", "beauty buddhism calm", "beauty beauty buddhism calm an do an do giao hoa h"),
    em!("👄", "beauty2", 7, "cơ thể hôn làm đẹp miệng môi co the hon lam dep", "beauty body kiss", "beauty2 beauty body kiss co the hon lam dep mieng "),
    em!("🌹", "beauty3", 4, "cây hoa hoa hồng màu đỏ sang trọng tình yêu valentine vẻ đẹp cay hoa hoa hong", "beauty elegant flower", "beauty3 beauty elegant flower cay hoa hoa hong mau"),
    em!("🫴", "beckon", 7, "bàn tay có lòng bàn tay hướng lên bắt đến mời gọi vẫy gọi ban tay co long ban tay huong len bat den", "beckon catch come", "beckon beckon catch come ban tay co long ban tay h"),
    em!("😴", "bed", 1, "không quan tâm mặt mặt đang ngủ mệt mỏi ngủ ngủ ngoan sao cũng được zzz khong quan tam mat mat dang ngu", "bed bedtime face", "bed bed bedtime face khong quan tam mat mat dang n"),
    em!("🛌", "bed2", 7, "chợp mắt khách sạn mệt mỏi ngủ ngủ ngoan nhé người trên giường say giấc chop mat khach san met moi", "bed bedtime good", "bed2 bed bedtime good chop mat khach san met moi n"),
    em!("🛏", "bed3", 7, "giường khách sạn ngủ giuong khach san ngu", "bed hotel sleep", "bed3 bed hotel sleep giuong khach san ngu giuong k"),
    em!("🥱", "bedtime", 6, "buồn ngủ chán không quan tâm mặt đang ngáp mặt ngáp mệt mỏi ngáp ngủ thôi sao cũng được buon ngu chan khong quan tam", "bedtime bored face", "bedtime bedtime bored face buon ngu chan khong qua"),
    em!("🍺", "beer", 5, "bia cốc đồ uống quán bar bia coc do uong", "alcohol ale bar", "beer alcohol ale bar bia coc do uong quan bar bia "),
    em!("🫚", "beer2", 7, "bia củ củ gừng gia vị rễ sức khỏe thảo mộc tự nhiên bia cu cu gung", "beer ginger health", "beer2 beer ginger health bia cu cu gung gia vi re "),
    em!("🫜", "beet", 7, "củ cải củ cải đường rau rễ vườn cu cai cu cai duong rau", "beet food garden", "beet beet food garden cu cai cu cai duong rau re v"),
    em!("😕", "befuddled", 1, "bối rối mặt mặt bối rối boi roi mat mat boi roi", "befuddled confused confusing", "befuddled befuddled confused confusing boi roi mat"),
    em!("🥺", "begging", 6, "lòng thương mặt cầu xin mắt cún con xin xỏ long thuong mat cau xin mat cun con", "begging big eyes", "begging begging big eyes long thuong mat cau xin m"),
    em!("🔰", "beginner", 3, "hình v ký hiệu của nhật cho người mới bắt đầu lá người mới bắt đầu nhật hinh v ky hieu cua nhat cho nguoi moi bat dau la", "beginner chevron green", "beginner beginner chevron green hinh v ky hieu cua"),
    em!("⛅", "behind", 1, "mặt trời mặt trời sau đám mây mây mat troi mat troi sau dam may may", "behind cloud cloudy", "behind behind cloud cloudy mat troi mat troi sau d"),
    em!("🌦", "behind2", 4, "mặt trời mặt trời sau đám mây mưa mây mưa mat troi mat troi sau dam may mua may", "behind cloud rain", "behind2 behind cloud rain mat troi mat troi sau da"),
    em!("🌤", "behind3", 4, "mặt trời mặt trời sau đám mây nhỏ mây mat troi mat troi sau dam may nho may", "behind cloud sun", "behind3 behind cloud sun mat troi mat troi sau dam"),
    em!("🌥", "behind4", 4, "mặt trời mặt trời sau đám mây lớn mây mat troi mat troi sau dam may lon may", "behind cloud sun", "behind4 behind cloud sun mat troi mat troi sau dam"),
    em!("🛎", "bell", 7, "chuông chuông gọi phục vụ khách sạn chuong chuong goi phuc vu khach san", "bell bellhop hotel", "bell bell bellhop hotel chuong chuong goi phuc vu "),
    em!("🔔", "bell2", 3, "cái chuông giờ nghỉ nhà thờ cai chuong gio nghi nha tho", "bell break church", "bell2 bell break church cai chuong gio nghi nha th"),
    em!("🫑", "bell3", 7, "ớt ớt chuông rau thức ăn ot ot chuong rau", "bell capsicum food", "bell3 bell capsicum food ot ot chuong rau thuc an "),
    em!("🎐", "bell4", 5, "chuông gió kêu vang lễ kỷ niệm chuong gio keu vang", "bell celebration chime", "bell4 bell celebration chime chuong gio keu vang l"),
    em!("🔕", "bell5", 3, "cấm chuông chuông với dấu gạch chéo im lặng tắt tiếng cam chuong chuong voi dau gach cheo", "bell forbidden mute", "bell5 bell forbidden mute cam chuong chuong voi da"),
    em!("🫃", "belly", 7, "bụng bầu căng phồng có thai người đàn ông mang bầu no đủ bung bau cang phong co thai", "belly bloated full", "belly belly bloated full bung bau cang phong co th"),
    em!("🫄", "belly2", 7, "bụng bầu căng phồng có thai người mang bầu no đủ bung bau cang phong co thai", "belly bloated full", "belly2 belly bloated full bung bau cang phong co t"),
    em!("♭", "bemolle", 1, "âm nhạc giáng nốt am nhac giang not", "bemolle flat music", "bemolle bemolle flat music am nhac giang not am nh"),
    em!("🦵", "bent", 6, "chân chân chân tay đá gập chân chan chan chan tay", "bent foot kick", "bent bent foot kick chan chan chan tay da gap chan"),
    em!("🍱", "bento", 5, "cơm bento hộp hộp cơm bento com bento hop hop com bento", "bento box food", "bento bento box food com bento hop hop com bento c"),
    em!("🫐", "berries", 7, "hoa quả màu xanh quả mọng quả việt quất thực phẩm hoa qua mau xanh qua mong", "berries berry bilberry", "berries berries berry bilberry hoa qua mau xanh qu"),
    em!("🍒", "berries2", 5, "anh đào hoa quả màu đỏ quả mọng thực vật trái cây anh dao hoa qua mau do", "berries cherries cherry", "berries2 berries cherries cherry anh dao hoa qua m"),
    em!("🍓", "berry", 5, "dâu tây quả mọng trái cây dau tay qua mong trai cay", "berry fruit strawberry", "berry berry fruit strawberry dau tay qua mong trai"),
    em!("💜", "bestest", 2, "tím trái tim tím tim trai tim tim", "143 bestest emotion", "bestest 143 bestest emotion tim trai tim tim tim t"),
    em!("👯", "bestie", 2, "bản sao bạn tâm giao bạn thân bộ đôi những người đeo tai thỏ phụ nữ đeo tai thỏ sinh đôi tai thỏ tiệc tùng vũ công ban sao ban tam giao ban than", "bestie bff bunny", "bestie bestie bff bunny ban sao ban tam giao ban t"),
    em!("🧃", "beverage", 6, "đồ uống hộp ngọt nước ép ống hút do uong hop ngot", "beverage box juice", "beverage beverage box juice do uong hop ngot nuoc "),
    em!("🍵", "beverage2", 5, "cốc đồ uống tách trà tách trà không có quai trà uống coc do uong tach tra", "beverage cup drink", "beverage2 beverage cup drink coc do uong tach tra "),
    em!("👥", "bff", 2, "bóng các bóng tượng bán thân tượng bán thân bong cac bong tuong ban than tuong ban than", "bff bust busts", "bff bff bust busts bong cac bong tuong ban than tu"),
    em!("🚳", "bicycle", 7, "bị cấm bị nghiêm cấm cấm xe đạp không xe đạp bi cam bi nghiem cam cam xe dap", "bicycle bicycles bike", "bicycle bicycle bicycles bike bi cam bi nghiem cam"),
    em!("🚵", "bicycle2", 7, "người đạp xe người đi xe đạp người đi xe đạp leo núi núi thể thao vận động viên vận động viên đua xe đạp xe đạp nguoi dap xe nguoi di xe dap nguoi di xe dap leo nui", "bicycle bicyclist bike", "bicycle2 bicycle bicyclist bike nguoi dap xe nguoi"),
    em!("🚴", "bicycle3", 7, "đạp xe người đạp xe người đi xe đạp thể thao vận động viên đua xe đạp xe đạp dap xe nguoi dap xe nguoi di xe dap", "bicycle bicyclist bike", "bicycle3 bicycle bicyclist bike dap xe nguoi dap x"),
    em!("🚲", "bicycle4", 7, "xe cộ xe đạp xe co xe dap", "bicycle bike class", "bicycle4 bicycle bike class xe co xe dap xe co xe "),
    em!("🫈", "bigfoot", 7, "chân to khổng lồ người rừng người tuyết nhiều lông rừng sinh vật bí ẩn yeti chan to khong lo nguoi rung", "bigfoot cryptid forest", "bigfoot bigfoot cryptid forest chan to khong lo ng"),
    em!("🔐", "bike", 3, "bảo mật chìa đóng khóa khóa với chìa bao mat chia dong", "bike closed key", "bike bike closed key bao mat chia dong khoa khoa v"),
    em!("💲", "billion", 2, "đô la ký hiệu đô la đậm tiền tiền tệ do la ky hieu do la dam tien", "billion cash charge", "billion billion cash charge do la ky hieu do la da"),
    em!("🚤", "billionaire", 7, "thuyền xuồng cao tốc thuyen xuong cao toc", "billionaire boat lake", "billionaire billionaire boat lake thuyen xuong cao"),
    em!("🚮", "bin", 7, "ký hiệu bỏ rác vào thùng thùng rác xả rác ky hieu bo rac vao thung thung rac xa rac", "bin litter litterbin", "bin bin litter litterbin ky hieu bo rac vao thung "),
    em!("☣", "biohazard", 1, "ký hiệu nguy hiểm sinh học ky hieu nguy hiem sinh hoc", "biohazard sign", "biohazard biohazard sign ky hieu nguy hiem sinh ho"),
    em!("🧬", "biologist", 6, "adn di truyền gien nhà sinh vật học sự sống tiến hóa adn di truyen gien", "biologist dna evolution", "biologist biologist dna evolution adn di truyen gi"),
    em!("🪺", "bird", 7, "làm tổ tổ có trứng lam to to co trung", "bird branch egg", "bird bird branch egg lam to to co trung lam to to "),
    em!("🕊", "bird2", 3, "bay bồ câu chim hòa bình bay bo cau chim", "bird dove fly", "bird2 bird dove fly bay bo cau chim hoa binh bay b"),
    em!("🪶", "bird3", 7, "bộ lông chim chuyến bay lông chim nhẹ bo long chim chuyen bay", "bird feather flight", "bird3 bird feather flight bo long chim chuyen bay "),
    em!("🦃", "bird4", 6, "chim gà tây tạ ơn chim ga tay ta on", "bird gobble thanksgiving", "bird4 bird gobble thanksgiving chim ga tay ta on c"),
    em!("🎁", "birthday", 5, "gói quà hộp lễ kỷ niệm quà quà tặng goi qua hop le ky niem", "birthday bow box", "birthday birthday bow box goi qua hop le ky niem q"),
    em!("🦟", "bite", 6, "bệnh con muỗi côn trùng đốt muỗi sốt sốt rét vi rút benh con muoi con trung", "bite disease fever", "bite bite disease fever benh con muoi con trung do"),
    em!("🔲", "black", 3, "hình học hình vuông nút nút hình vuông màu đen hinh hoc hinh vuong nut", "black button geometric", "black black button geometric hinh hoc hinh vuong n"),
    em!("⚫", "black2", 1, "hình học hình tròn hình tròn màu đen hinh hoc hinh tron hinh tron mau den", "black circle geometric", "black2 black circle geometric hinh hoc hinh tron h"),
    em!("🖤", "black3", 3, "đen điều ác tim đen xấu den dieu ac tim den", "black evil heart", "black3 black evil heart den dieu ac tim den xau de"),
    em!("🏴", "black4", 5, "cờ đen vẫy co den vay", "black flag waving", "black4 black flag waving co den vay co den vay"),
    em!("⬛", "black5", 3, "hình học hình vuông hình vuông lớn màu đen hinh hoc hinh vuong hinh vuong lon mau den", "black geometric large", "black5 black geometric large hinh hoc hinh vuong h"),
    em!("◼", "black6", 7, "hình học hình vuông hình vuông trung bình màu đen hinh hoc hinh vuong hinh vuong trung binh mau den", "black geometric medium", "black6 black geometric medium hinh hoc hinh vuong "),
    em!("◾", "black7", 7, "hình học hình vuông hình vuông nhỏ vừa màu đen hinh hoc hinh vuong hinh vuong nho vua mau den", "black geometric medium-small", "black7 black geometric medium-small hinh hoc hinh "),
    em!("▪", "black8", 7, "hình học hình màu đen hình vuông hình vuông màu đen hình vuông nhỏ màu đen hinh hoc hinh mau den hinh vuong", "black geometric small", "black8 black geometric small hinh hoc hinh mau den"),
    em!("✒", "black9", 7, "bút bút mực ngòi ngòi bút đen but but muc ngoi", "black nib pen", "black9 black nib pen but but muc ngoi ngoi but den"),
    em!("🛼", "blades", 7, "con lăn giày trượt giày trượt patin thể thao trượt patin con lan giay truot giay truot patin", "blades roller skate", "blades blades roller skate con lan giay truot giay"),
    em!("🩸", "bleed", 7, "chấn thương chu kỳ kinh nguyệt giọt máu hiến máu thuốc y tế chan thuong chu ky kinh nguyet giot mau", "bleed blood donation", "bleed bleed blood donation chan thuong chu ky kinh"),
    em!("⛪", "bless", 1, "cầu nguyện cây thánh giá đạo cơ đốc nhà thờ tôn giáo cau nguyen cay thanh gia dao co doc", "bless chapel christian", "bless bless chapel christian cau nguyen cay thanh "),
    em!("🫷", "block", 7, "bàn tay bàn tay đẩy sang trái chặn chờ đập tay đẩy dừng dừng lại sang trái thôi từ chối ban tay ban tay day sang trai chan", "block five halt", "block block five halt ban tay ban tay day sang tra"),
    em!("🫸", "block2", 7, "bàn tay bàn tay đẩy sang phải chặn chờ đập tay đẩy dừng dừng lại sang phải thôi từ chối ban tay ban tay day sang phai chan", "block five halt", "block2 block five halt ban tay ban tay day sang ph"),
    em!("👱", "blond", 2, "người tóc vàng hoe tóc vàng hoe nguoi toc vang hoe toc vang hoe", "blond blond-haired human", "blond blond blond-haired human nguoi toc vang hoe "),
    em!("🧛", "blood", 6, "bất tử đáng sợ dracula halloween hóa trang ma cà rồng máu răng nanh siêu nhiên xác sống bat tu dang so dracula", "blood dracula fangs", "blood blood dracula fangs bat tu dang so dracula h"),
    em!("🪻", "bloom", 7, "bluebonnet bụi hoa cây đậu lupin hoa hoa dạ lan hương hoa len mũ xanh hoa mõm sói hoa oải hương hoa tiên ông hoa tử đinh hương lục bình màu chàm mùa xuân oải hương tím bluebonnet bui hoa cay", "bloom bluebonnet flower", "bloom bloom bluebonnet flower bluebonnet bui hoa c"),
    em!("🌼", "blossom", 4, "bồ công anh hoa thực vật bo cong anh hoa thuc vat", "blossom buttercup dandelion", "blossom blossom buttercup dandelion bo cong anh ho"),
    em!("🌸", "blossom2", 4, "hoa hoa anh đào thực vật hoa hoa anh dao thuc vat", "blossom cherry flower", "blossom2 blossom cherry flower hoa hoa anh dao thu"),
    em!("🌷", "blossom3", 4, "hoa hoa tulip thực vật hoa hoa tulip thuc vat", "blossom flower growth", "blossom3 blossom flower growth hoa hoa tulip thuc "),
    em!("👚", "blouse", 2, "nữ quần áo quần áo nữ nu quan ao quan ao nu", "blouse clothes clothing", "blouse blouse clothes clothing nu quan ao quan ao "),
    em!("🌬", "blow", 4, "đám mây gió khuôn mặt gió mặt thổi dam may gio khuon mat gio", "blow cloud face", "blow blow cloud face dam may gio khuon mat gio mat"),
    em!("🍃", "blow2", 5, "gió lá cây lá rung rinh trong gió rung thổi gio la cay la rung rinh trong gio", "blow flutter fluttering", "blow2 blow flutter fluttering gio la cay la rung r"),
    em!("🤯", "blown", 6, "bị sốc đầu nổ tung nổ bi soc dau no tung no", "blown explode exploding", "blown blown explode exploding bi soc dau no tung n"),
    em!("🩵", "blue", 7, "143 cảm xúc đặc biệt dễ thương thích trái tim trái tim màu xanh dương nhạt xanh dương nhạt xanh lơ xanh mòng két yêu 143 cam xuc dac biet", "143 blue cute", "blue 143 blue cute 143 cam xuc dac biet de thuong "),
    em!("🟦", "blue10", 7, "hình vuông hình vuông màu xanh da trời màu lam màu xanh da trời ô vuông hinh vuong hinh vuong mau xanh da troi mau lam", "blue square", "blue10 blue square hinh vuong hinh vuong mau xanh "),
    em!("💙", "blue2", 2, "màu lam trái tim màu lam mau lam trai tim mau lam", "143 blue emotion", "blue2 143 blue emotion mau lam trai tim mau lam ma"),
    em!("🥶", "blue3", 6, "đóng băng lạnh lạnh cứng mặt lạnh mặt xanh tê cóng dong bang lanh lanh cung", "blue blue-faced cold", "blue3 blue blue-faced cold dong bang lanh lanh cun"),
    em!("📘", "blue4", 2, "sách sách màu lam xanh lam sach sach mau lam xanh lam", "blue book education", "blue4 blue book education sach sach mau lam xanh l"),
    em!("👕", "blue5", 2, "áo phông áo sơ mi áo thun quần áo ao phong ao so mi ao thun", "blue casual clothes", "blue5 blue casual clothes ao phong ao so mi ao thu"),
    em!("👖", "blue6", 2, "quần quần áo quần bò quần dài quan quan ao quan bo", "blue casual clothes", "blue6 blue casual clothes quan quan ao quan bo qua"),
    em!("🔵", "blue7", 3, "hình học hình tròn hình tròn màu lam màu lam hinh hoc hinh tron hinh tron mau lam", "blue circle geometric", "blue7 blue circle geometric hinh hoc hinh tron hin"),
    em!("🔷", "blue8", 3, "hình học hình thoi hình thoi lớn màu lam màu lam hinh hoc hinh thoi hinh thoi lon mau lam", "blue diamond geometric", "blue8 blue diamond geometric hinh hoc hinh thoi hi"),
    em!("🔹", "blue9", 3, "hình học hình thoi hình thoi nhỏ màu lam màu lam hinh hoc hinh thoi hinh thoi nho mau lam", "blue diamond geometric", "blue9 blue diamond geometric hinh hoc hinh thoi hi"),
    em!("📀", "bluray", 2, "chuẩn đĩa quang đĩa dvd máy tính quang chuan dia quang dia dvd", "blu-ray cd computer", "bluray blu-ray cd computer chuan dia quang dia dvd"),
    em!("💿", "bluray2", 2, "cd đĩa máy tính quang cd dia may tinh", "blu-ray cd computer", "bluray2 blu-ray cd computer cd dia may tinh quang "),
    em!("😊", "blush", 1, "cười mỉm đỏ mặt hài lòng mắt mặt mặt tươi cười với đôi mắt biết cười mỉm cười vui mừng cuoi mim do mat hai long", "blush eye eyes", "blush blush eye eyes cuoi mim do mat hai long mat "),
    em!("🛹", "board", 7, "ván ván trượt van van truot", "board skate skateboard", "board board skate skateboard van van truot van van"),
    em!("🛶", "boat", 7, "thuyền xuồng thuyen xuong", "boat canoe", "boat boat canoe thuyen xuong thuyen xuong"),
    em!("🚣", "boat2", 7, "bè câu cá hồ người chèo thuyền sông thuyền thuyền có mái chèo xuồng be cau ca ho", "boat canoe cruise", "boat2 boat canoe cruise be cau ca ho nguoi cheo th"),
    em!("⛴", "boat3", 1, "hành khách phà thuyền hanh khach pha thuyen", "boat ferry passenger", "boat3 boat ferry passenger hanh khach pha thuyen h"),
    em!("🛥", "boat4", 7, "thuyền thuyền máy thuyen thuyen may", "boat motor motorboat", "boat4 boat motor motorboat thuyen thuyen may thuye"),
    em!("🚢", "boat5", 7, "di chuyển hành khách tàu thủy thuyền di chuyen hanh khach tau thuy", "boat passenger ship", "boat5 boat passenger ship di chuyen hanh khach tau"),
    em!("⛵", "boat6", 1, "biển du thuyền khu nghỉ dưỡng thuyền thuyền buồm bien du thuyen khu nghi duong", "boat resort sailboat", "boat6 boat resort sailboat bien du thuyen khu nghi"),
    em!("🧋", "boba", 6, "bong bóng ngọc trai sữa trà trân châu bong bong ngoc trai sua trasua", "boba bubble food", "boba boba bubble food bong bong ngoc trai sua tra "),
    em!("👁", "body", 7, "cơ thể mắt một mắt co the mat mot mat", "1 body eye", "body 1 body eye co the mat mot mat co the mat mot "),
    em!("💀", "body2", 2, "cái chết đầu lâu mặt quái vật truyện cổ tích cai chet dau lau mat", "body dead death", "body2 body dead death cai chet dau lau mat quai va"),
    em!("👂", "body3", 7, "âm thanh cơ thể nghe tai am thanh co the nghe", "body ear ears", "body3 body ear ears am thanh co the nghe tai am th"),
    em!("👀", "body4", 7, "đôi mắt mắt mặt doi mat mat mat", "body eye eyes", "body4 body eye eyes doi mat mat mat doi mat mat ma"),
    em!("👅", "body5", 7, "cơ thể lưỡi co the luoi", "body lick slurp", "body5 body lick slurp co the luoi co the luoi"),
    em!("👃", "body6", 7, "cơ thể mũi co the mui", "body nose noses", "body6 body nose noses co the mui co the mui"),
    em!("🥬", "bok", 6, "cải bắp cải thìa cải xoăn rau diếp salat xanh lá cai bap cai thia cai xoan", "bok burgers cabbage", "bok bok burgers cabbage cai bap cai thia cai xoan "),
    em!("🎥", "bollywood", 5, "bollywood hollywood máy quay phim phim rạp chiếu phim bollywood hollywood may quay phim", "bollywood camera cinema", "bollywood bollywood camera cinema bollywood hollyw"),
    em!("🔩", "bolt", 3, "bu lông đai ốc đai ốc và bu lông dụng cụ bu long dai oc dai oc va bu long", "bolt home improvement", "bolt bolt home improvement bu long dai oc dai oc v"),
    em!("💥", "bomb", 2, "bom bùng nổ hài hước nổ va chạm bom bung no hai huoc", "bomb boom collide", "bomb bomb boom collide bom bung no hai huoc no va "),
    em!("💣", "bomb2", 2, "bom hài hước nguy hiểm nổ bom hai huoc nguy hiem", "bomb boom comic", "bomb2 bomb boom comic bom hai huoc nguy hiem no bo"),
    em!("🦴", "bone", 6, "bộ xương chó xương xương đòn bo xuong cho xuong", "bone bones dog", "bone bone bones dog bo xuong cho xuong xuong don b"),
    em!("🍗", "bone2", 5, "chân đói đùi gà gà gà tây gia cầm xương chan doi dui ga", "bone chicken drumstick", "bone2 bone chicken drumstick chan doi dui ga ga ga"),
    em!("☠", "bone3", 1, "cái chết đầu lâu đầu lâu xương chéo mặt quái vật sọ xương chéo cai chet dau lau dau lau xuong cheo", "bone crossbones dead", "bone3 bone crossbones dead cai chet dau lau dau la"),
    em!("🍖", "bone4", 5, "thịt thịt bám xương xương thit thit bam xuong xuong", "bone meat", "bone4 bone meat thit thit bam xuong xuong thit thi"),
    em!("🩻", "bones", 7, "bác sĩ bộ xương x-quang xương y tế bac si bo xuong x-quang", "bones doctor medical", "bones bones doctor medical bac si bo xuong x-quang"),
    em!("👻", "boo", 2, "ma mặt quái vật sinh vật truyện cổ tích tưởng tượng ma mat quai vat", "boo creature excited", "boo boo creature excited ma mat quai vat sinh vat "),
    em!("📚", "book", 2, "đọc học tập sách thư viện tri thức trường học doc hoc tap sach", "book books education", "book book books education doc hoc tap sach thu vie"),
    em!("📕", "book2", 2, "đóng giáo dục sách dong giao duc sach", "book closed education", "book2 book closed education dong giao duc sach don"),
    em!("📔", "book3", 2, "bìa sách sổ ghi chép sổ ghi chép có bìa trang trí trang trí bia sach so ghi chep", "book cover decorated", "book3 book cover decorated bia sach so ghi chep so"),
    em!("📗", "book4", 2, "giáo dục sách sách màu lục thư viện xanh lục giao duc sach sach mau luc", "book education fantasy", "book4 book education fantasy giao duc sach sach ma"),
    em!("📖", "book5", 2, "mở sách sách đang mở mo sach sach dang mo", "book education fantasy", "book5 book education fantasy mo sach sach dang mo "),
    em!("📙", "book6", 2, "màu cam sách sách màu cam mau cam sach sach mau cam", "book education fantasy", "book6 book education fantasy mau cam sach sach mau"),
    em!("🔖", "bookmark", 3, "đánh dấu đánh dấu trang danh dau danh dau trang", "bookmark mark", "bookmark bookmark mark danh dau danh dau trang dan"),
    em!("📑", "bookmark2", 2, "đánh dấu dấu trang tab tab dấu trang danh dau dau trang tab", "bookmark mark marker", "bookmark2 bookmark mark marker danh dau dau trang "),
    em!("🎆", "boom", 5, "giải trí lễ kỷ niệm pháo hoa giai tri le ky niem phao hoa", "boom celebration entertainment", "boom boom celebration entertainment giai tri le ky"),
    em!("🎇", "boom2", 5, "chói sáng lễ kỷ niệm pháo bông pháo hoa choi sang le ky niem phao bong", "boom celebration fireworks", "boom2 boom celebration fireworks choi sang le ky n"),
    em!("🪃", "boomerang", 7, "australia bật lại boomerang bumơrang dội lại thổ dân vũ khí australia bat lai boomerang", "boomerang rebound repercussion", "boomerang boomerang rebound repercussion australia"),
    em!("👢", "boot", 2, "bốt giày giày bốt nữ phụ nữ quần áo bot giay giay bot nu", "boot clothes clothing", "boot boot clothes clothing bot giay giay bot nu ph"),
    em!("😒", "bored", 1, "buồn không vui mặt buon khong vui mat", "... bored face", "bored ... bored face buon khong vui mat buon khong"),
    em!("💅", "bored2", 2, "chăm sóc đánh bóng làm móng tay móng tay mỹ phẩm sơn móng tay cham soc danh bong lam mong tay", "bored care cosmetics", "bored2 bored care cosmetics cham soc danh bong lam"),
    em!("😏", "boss", 1, "cười khẩy mặt mặt cười khẩy cuoi khay mat mat cuoi khay", "boss dapper face", "boss boss dapper face cuoi khay mat mat cuoi khay "),
    em!("🧴", "bottle", 6, "chai sữa dưỡng da dầu gội kem chống nắng kem dưỡng ẩm sữa dưỡng da chai sua duong da dau goi kem chong nang", "bottle lotion moisturizer", "bottle bottle lotion moisturizer chai sua duong da"),
    em!("🪨", "boulder", 7, "đá hòn đá nặng rắn tảng đá da hon da nang", "boulder heavy rock", "boulder boulder heavy rock da hon da nang ran tang"),
    em!("🥣", "bowl", 6, "bát bữa sáng cháo ngũ cốc thìa yến mạch bat bua sang chao", "bowl breakfast cereal", "bowl bowl breakfast cereal bat bua sang chao ngu c"),
    em!("🗃", "box", 3, "hộp hộp đựng hồ sơ tệp thẻ hop hop dung ho so tep", "box card file", "box box card file hop hop dung ho so tep the hop h"),
    em!("🧰", "box2", 6, "cơ khí dụng cụ hòm hộp dụng cụ thợ máy co khi dung cu hom", "box chest mechanic", "box2 box chest mechanic co khi dung cu hom hop dun"),
    em!("🥡", "box3", 6, "cái xô đũa giao hàng hàu hộp mang đi đồ ăn cai xo dua giao hang", "box chopsticks delivery", "box3 box chopsticks delivery cai xo dua giao hang "),
    em!("📦", "box4", 2, "bưu kiện gói hộp buu kien goi hop", "box communication delivery", "box4 box communication delivery buu kien goi hop b"),
    em!("📥", "box5", 2, "hộp hộp thư đến khay khay thư đến nhận thư hop hop thu den khay", "box email inbox", "box5 box email inbox hop hop thu den khay khay thu"),
    em!("📤", "box6", 2, "đã gửi hộp hộp thư đi khay khay thư đi thư da gui hop hop thu di", "box email letter", "box6 box email letter da gui hop hop thu di khay k"),
    em!("🥊", "boxing", 6, "găng tay găng tay quyền anh quyền anh gang tay gang tay quyen anh quyen anh", "boxing glove", "boxing boxing glove gang tay gang tay quyen anh qu"),
    em!("👦", "boy", 2, "cậu bé con trai cau be con trai", "boy bright-eyed child", "boy boy bright-eyed child cau be con trai cau be c"),
    em!("🦕", "brachiosaurus", 6, "khủng long chân thằn lằn khủng long to ăn cây cối thằn lằn hai óc uyển long khung long chan than lan khung long to an cay coi than lan hai oc", "brachiosaurus brontosaurus dinosaur", "brachiosaurus brachiosaurus brontosaurus dinosaur "),
    em!("🧠", "brain", 6, "não thông minh nao thong minh", "brain intelligent smart", "brain brain intelligent smart nao thong minh nao t"),
    em!("🤓", "brainy", 6, "bốn mắt chuyên gia đam mê mặt mặt mọt sách mọt sách thông minh bon mat chuyen gia dam me", "brainy clever expert", "brainy brainy clever expert bon mat chuyen gia dam"),
    em!("🪹", "branch", 7, "làm tổ tổ trống rỗng lam to to trong rong", "branch empty home", "branch branch empty home lam to to trong rong lam "),
    em!("🪊", "brass", 7, "âm nhạc buồn đồng jazz nhạc cụ trượt am nhac buon dong", "brass instrument jazz", "brass brass instrument jazz am nhac buon dong jazz"),
    em!("🥐", "bread", 6, "bánh móng ngựa bánh mỳ bánh sừng bò pháp thức ăn banh mong ngua banh my banh sung bo", "bread breakfast crescent", "bread bread breakfast crescent banh mong ngua banh"),
    em!("🍞", "bread2", 5, "bánh mì bánh mì nướng lúa mì ngũ cốc nhà hàng ổ bánh mì thực phẩm tinh bột banh mi banh mi nuong lua mi", "bread carbs food", "bread2 bread carbs food banh mi banh mi nuong lua "),
    em!("🥪", "bread3", 6, "bánh mỳ bánh mỳ kẹp banh my banh my kep", "bread sandwich", "bread3 bread sandwich banh my banh my kep banh my "),
    em!("💔", "break", 2, "bị vỡ buồn cô đơn trái tim tan vỡ vỡ bi vo buon co don", "break broken crushed", "break break broken crushed bi vo buon co don trai "),
    em!("🍴", "breakfast", 5, "ăn ăn sáng bữa sáng bữa tối bữa trưa cho ăn dao dĩa đồ ăn đói nấu ăn ngon ngon miệng nhà hàng an an sang bua sang", "breakfast breaky cooking", "breakfast breakfast breaky cooking an an sang bua "),
    em!("🍳", "breakfast2", 5, "cái chảo chiên nấu ăn trứng cai chao chien nau an", "breakfast cooking easy", "breakfast2 breakfast cooking easy cai chao chien n"),
    em!("🥞", "breakfast3", 6, "bánh kếp thức ăn banh kep thuc an", "breakfast crepe food", "breakfast3 breakfast crepe food banh kep thuc an b"),
    em!("🍩", "breakfast4", 5, "bánh rán vòng món tráng miệng ngọt banh ran vong mon trang mieng ngot", "breakfast dessert donut", "breakfast4 breakfast dessert donut banh ran vong m"),
    em!("🥚", "breakfast5", 6, "bữa sáng đồ ăn trứng bua sang do an trung", "breakfast egg food", "breakfast5 breakfast egg food bua sang do an trung"),
    em!("🧇", "breakfast6", 6, "bánh quế bữa sáng cứng cỏi thiếu quyết đoán banh que bua sang cung coi", "breakfast indecisive iron", "breakfast6 breakfast indecisive iron banh que bua "),
    em!("🫫", "breaking", 7, "sự căng thẳng sự che giấu sự chuyển hoá sự hé lộ sự kiên cường sự sụp đổ sự tan vỡ su cang thang su che giau su chuyen hoa", "breaking crumbling masking", "breaking breaking crumbling masking su cang thang "),
    em!("🫁", "breath", 7, "cơ quan hít vào hô hấp hơi thở phổi thở thở ra co quan hit vao ho hap", "breath breathe exhalation", "breath breath breathe exhalation co quan hit vao h"),
    em!("🫖", "brew", 7, "ấm trà đồ uống thực phẩm trà ủ am tra do uong thuc pham", "brew drink food", "brew brew drink food am tra do uong thuc pham tra "),
    em!("🧱", "brick", 6, "đất sét gạch tường vữa dat set gach tuong", "brick bricks clay", "brick brick bricks clay dat set gach tuong vua dat"),
    em!("💼", "briefcase", 2, "cặp tài liệu văn phòng cap tai lieu van phong", "briefcase office", "briefcase briefcase office cap tai lieu van phong "),
    em!("🔆", "bright", 3, "độ sáng nút sáng sáng do sang nut sang sang", "bright brightness button", "bright bright brightness button do sang nut sang s"),
    em!("🌝", "bright2", 4, "khuôn mặt trăng tròn mặt mặt trăng sáng tròn khuon mat trang tron mat mat trang", "bright face full", "bright2 bright face full khuon mat trang tron mat "),
    em!("☀", "bright3", 1, "mặt trời nắng nóng sáng thời tiết tia mat troi nang nong", "bright rays space", "bright3 bright rays space mat troi nang nong sang "),
    em!("👧", "brighteyed", 2, "bím tóc cô gái con gái cung hoàng đạo trẻ xử nữ bim toc co gai con gai", "bright-eyed child daughter", "brighteyed bright-eyed child daughter bim toc co g"),
    em!("🧒", "brighteyed2", 6, "giới tính chung giới tính không xác định trẻ trẻ em gioi tinh chung gioi tinh khong xac dinh tre", "bright-eyed child grandchild", "brighteyed2 bright-eyed child grandchild gioi tinh"),
    em!("🔅", "brightness", 3, "độ sáng mờ nút mờ thấp do sang mo nut mo", "brightness button dim", "brightness brightness button dim do sang mo nut mo"),
    em!("🫝", "brine", 7, "dưa chuột dưa chuột bao tử gia vị lên men nước muối rắc rối tương ớt ngọt dua chuot dua chuot bao tu gia vi", "brine condiment cucumber", "brine brine condiment cucumber dua chuot dua chuot"),
    em!("🛜", "broadband", 7, "băng thông rộng bộ định tuyến điện thoại thông minh hotspot internet kết nối không dây mạng mạng lan máy tính wifi bang thong rong bo dinh tuyen dien thoai thong minh", "broadband computer connectivity", "broadband broadband computer connectivity bang tho"),
    em!("🥦", "broccoli", 6, "bông cải xanh cải bắp dại hoa lơ xúp lơ xanh bong cai xanh cai bap dai hoa lo", "broccoli cabbage wild", "broccoli broccoli cabbage wild bong cai xanh cai b"),
    em!("🧹", "broom", 6, "cây chổi làm sạch phù thủy quét quét dọn cay choi lam sach phu thuy", "broom cleaning sweeping", "broom broom cleaning sweeping cay choi lam sach ph"),
    em!("🤎", "brown", 6, "màu nâu trái tim trái tim màu nâu mau nau trai tim trai tim mau nau", "143 brown heart", "brown 143 brown heart mau nau trai tim trai tim ma"),
    em!("🟤", "brown2", 7, "hình tròn hình tròn màu nâu màu nâu vòng tròn hinh tron hinh tron mau nau mau nau", "brown circle", "brown2 brown circle hinh tron hinh tron mau nau ma"),
    em!("👞", "brown3", 2, "đàn ông giày giày nam quần áo dan ong giay giay nam", "brown clothes clothing", "brown3 brown clothes clothing dan ong giay giay na"),
    em!("🟫", "brown4", 7, "hình vuông hình vuông màu nâu màu nâu ô vuông hinh vuong hinh vuong mau nau mau nau", "brown square", "brown4 brown square hinh vuong hinh vuong mau nau "),
    em!("🧥", "brr", 6, "áo choàng áo khoác lạnh ao choang ao khoac lanh", "brr bundle coat", "brr brr bundle coat ao choang ao khoac lanh ao cho"),
    em!("💩", "bs", 2, "chất thải đống phân hài hước khuôn mặt phân quái vật chat thai dong phan hai huoc", "bs comic doo", "bs bs comic doo chat thai dong phan hai huoc khuon"),
    em!("🫧", "bubble", 7, "bong bóng dưới nước ợ hơi sạch sẽ xà phòng bong bong duoi nuoc o hoi", "bubble bubbles burp", "bubble bubble bubbles burp bong bong duoi nuoc o h"),
    em!("🪣", "bucket", 7, "thùng thùng to xô thung thung to xo", "bucket cask pail", "bucket bucket cask pail thung thung to xo thung th"),
    em!("💂", "buckingham", 2, "bảo vệ cung điện buckingham london mũ bảo hiểm bao ve cung dien buckingham london", "buckingham guard helmet", "buckingham buckingham guard helmet bao ve cung die"),
    em!("☸", "buddhist", 1, "bánh xe đạo phật pháp pháp luân phật giáo tôn giáo banh xe dao phat phap", "buddhist dharma religion", "buddhist buddhist dharma religion banh xe dao phat"),
    em!("👷", "build", 2, "công nhân công nhân xây dựng mũ mũ bảo hiểm sửa chữa tu sửa xây dựng cong nhan cong nhan xay dung mu", "build construction fix", "build build construction fix cong nhan cong nhan x"),
    em!("🏪", "building", 5, "cửa hàng cửa hàng tiện lợi tiện lợi cua hang cua hang tien loi tien loi", "24 building convenience", "building 24 building convenience cua hang cua hang"),
    em!("🏠", "building10", 5, "ngôi nhà nhà ngoi nha nha", "building country heart", "building10 building country heart ngoi nha nha ngo"),
    em!("🏬", "building11", 5, "cửa hàng cửa hàng bách hóa cua hang cua hang bach hoa", "building department store", "building11 building department store cua hang cua "),
    em!("🏥", "building12", 5, "bác sĩ bệnh viện thuốc bac si benh vien thuoc", "building doctor hospital", "building12 building doctor hospital bac si benh vi"),
    em!("🌇", "building13", 4, "chạng vạng hoàng hôn mặt trời chang vang hoang hon mat troi", "building dusk sun", "building13 building dusk sun chang vang hoang hon "),
    em!("🏭", "building14", 5, "nhà máy tòa nhà nha may toa nha", "building factory", "building14 building factory nha may toa nha nha ma"),
    em!("🏨", "building15", 5, "khách sạn tòa nhà khach san toa nha", "building hotel", "building15 building hotel khach san toa nha khach "),
    em!("🏩", "building16", 5, "khách sạn khách sạn tình yêu tình yêu khach san khach san tinh yeu tinh yeu", "building hotel love", "building16 building hotel love khach san khach san"),
    em!("🏫", "building17", 5, "tòa nhà trường học toa nha truong hoc", "building school", "building17 building school toa nha truong hoc toa "),
    em!("🏤", "building2", 5, "bưu điện kiểu châu âu buu dien kieu chau au", "building european office", "building2 building european office buu dien kieu c"),
    em!("🏣", "building3", 5, "bưu điện bưu điện nhật bản kiểu nhật buu dien buu dien nhat ban kieu nhat", "building japanese office", "building3 building japanese office buu dien buu di"),
    em!("🏰", "building4", 5, "kiểu châu âu lâu đài kieu chau au lau dai", "building castle european", "building4 building castle european kieu chau au la"),
    em!("🏯", "building5", 5, "kiểu nhật lâu đài lâu đài nhật bản kieu nhat lau dai lau dai nhat ban", "building castle japanese", "building5 building castle japanese kieu nhat lau d"),
    em!("🏢", "building6", 5, "công việc dạng lập phương thành phố tòa nhà văn phòng cong viec dang lap phuong thanh pho", "building city cubical", "building6 building city cubical cong viec dang lap"),
    em!("🏛", "building7", 5, "cổ điển tòa nhà cổ điển co dien toa nha co dien", "building classical", "building7 building classical co dien toa nha co di"),
    em!("🏗", "building8", 5, "cần cẩu công trường xây dựng xây dựng can cau cong truong xay dung xay dung", "building construction crane", "building8 building construction crane can cau cong"),
    em!("🏡", "building9", 5, "ngôi nhà nhà nhà có vườn vườn ngoi nha nha nha co vuon", "building country garden", "building9 building country garden ngoi nha nha nha"),
    em!("💡", "bulb", 2, "ánh sáng bóng đèn điện hài hước ý tưởng anh sang bong den dien idea", "bulb comic electric", "bulb bulb comic electric anh sang bong den dien ha"),
    em!("🎯", "bull", 5, "hồng tâm mục tiêu phi tiêu trò chơi trúng đích hong tam muc tieu phi tieu", "bull bullseye dart", "bull bull bullseye dart hong tam muc tieu phi tieu"),
    em!("♉", "bull2", 1, "bò đực chòm sao cung hoàng đạo kim ngưu lá số tử vi bo duc chom sao cung hoang dao", "bull horoscope ox", "bull2 bull horoscope ox bo duc chom sao cung hoang"),
    em!("🚅", "bullet", 7, "đường sắt tàu cao tốc nhật bản tàu hỏa tàu viên đạn tốc độ viên đạn duong sat tau cao toc nhat ban tau hoa", "bullet high-speed nose", "bullet bullet high-speed nose duong sat tau cao to"),
    em!("◦", "bullet2", 7, "dấu đầu dòng rỗng dau dau dong rong", "bullet hollow", "bullet2 bullet hollow dau dau dong rong dau dau do"),
    em!("◘", "bullet3", 7, "dấu đầu dòng ngược dau dau dong nguoc", "bullet inverse", "bullet3 bullet inverse dau dau dong nguoc dau dau "),
    em!("🧣", "bundle", 6, "cổ khăn quàng lạnh ủ ấm co khan quang lanh", "bundle cold neck", "bundle bundle cold neck co khan quang lanh u am co"),
    em!("🛟", "buoy", 7, "an toàn cấp cứu cứu hộ phao cứu sinh phao nổi phương tiện cứu hộ an toan cap cuu cuu ho", "buoy float life", "buoy buoy float life an toan cap cuu cuu ho phao c"),
    em!("🍔", "burger", 5, "bánh hamburger bánh kẹp banh hamburger banh kep", "burger eat fast", "burger burger eat fast banh hamburger banh kep ban"),
    em!("🌯", "burrito", 4, "bánh burrito bánh mexico banh burrito banh mexico", "burrito mexican wrap", "burrito burrito mexican wrap banh burrito banh mex"),
    em!("🪏", "bury", 7, "đào lỗ thuổng xẻng xúc dao lo thuong", "bury dig garden", "bury bury dig garden dao lo thuong xeng xuc dao lo"),
    em!("🚏", "bus", 7, "điểm dừng xe buýt dừng lại xe buýt diem dung xe buyt dung lai xe buyt", "bus busstop stop", "bus bus busstop stop diem dung xe buyt dung lai xe"),
    em!("🚋", "bus2", 7, "ô tô điện tàu điện toa xe xe điện o to dien tau dien toa xe", "bus car tram", "bus2 bus car tram o to dien tau dien toa xe xe die"),
    em!("🚍", "bus3", 7, "đang tới xe buýt xe buýt đang tới dang toi xe buyt xe buyt dang toi", "bus cars oncoming", "bus3 bus cars oncoming dang toi xe buyt xe buyt da"),
    em!("🚐", "bus4", 7, "xe buýt xe buýt nhỏ xe cộ xe buyt xe buyt nho xe co", "bus drive minibus", "bus4 bus drive minibus xe buyt xe buyt nho xe co x"),
    em!("🚌", "bus5", 7, "trường học xe buýt xe cộ truong hoc xe buyt xe co", "bus school vehicle", "bus5 bus school vehicle truong hoc xe buyt xe co t"),
    em!("🚎", "bus6", 7, "ô tô điện xe buýt xe điện xe goòng o to dien xe buyt xe dien", "bus tram trolley", "bus6 bus tram trolley o to dien xe buyt xe dien xe"),
    em!("🈺", "business", 7, "“mở cửa kinh doanh” chữ tượng hình nút tiếng nhật “mở cửa kinh doanh” tiếng nhật “mo cua kinh doanh” chu tuong hinh nut tieng nhat “mo cua kinh doanh”", "business button ideograph", "business business button ideograph “mo cua kinh "),
    em!("🕴", "business2", 3, "bộ đồ đàn ông kinh doanh người đàn ông mặc vest đang bay lên bo do dan ong kinh doanh", "business levitating person", "business2 business levitating person bo do dan ong"),
    em!("👤", "bust", 2, "bóng bóng tượng bán thân tượng bán thân bong bong tuong ban than tuong ban than", "bust mysterious shadow", "bust bust mysterious shadow bong bong tuong ban th"),
    em!("🧈", "butter", 6, "bơ bơ sữa bo bo sua", "butter dairy", "butter butter dairy bo bo sua bo bo sua"),
    em!("🦋", "butterfly", 6, "bướm côn trùng đẹp buom con trung dep", "butterfly insect pretty", "butterfly butterfly insect pretty buom con trung d"),
    em!("🆑", "button", 7, "cl nút cl cl nut cl", "button cl", "button button cl cl nut cl cl nut cl"),
    em!("🈶", "button10", 7, "“không miễn phí” chữ tượng hình nút tiếng nhật “không miễn phí” tiếng nhật “khong mien phi” chu tuong hinh nut tieng nhat “khong mien phi”", "button charge free", "button10 button charge free “khong mien phi” c"),
    em!("⏺", "button11", 7, "ghi lại hình tròn nút ghi ghi lai hinh tron nut ghi", "button circle record", "button11 button circle record ghi lai hinh tron nu"),
    em!("㊗", "button12", 7, "“chúc mừng” &quot;chúc mừng&quot; bằng tiếng nhật chữ tượng hình nút tiếng nhật “chúc mừng” tiếng nhật “chuc mung” &quot;chuc mung&quot; bang tieng nhat chu tuong hinh", "button congratulations ideograph", "button12 button congratulations ideograph “chuc "),
    em!("🈹", "button13", 7, "“giảm giá” chữ tượng hình nút tiếng nhật “giảm giá” tiếng nhật “giam gia” chu tuong hinh nut tieng nhat “giam gia”", "button discount ideograph", "button13 button discount ideograph “giam gia” "),
    em!("⏏", "button14", 7, "nút tháo tháo nut thao thao", "button eject", "button14 button eject nut thao thao nut thao thao"),
    em!("🔳", "button15", 3, "hình học hình vuông mờ nút nút hình vuông màu trắng hinh hoc hinh vuong mo", "button geometric outlined", "button15 button geometric outlined hinh hoc hinh v"),
    em!("🔘", "button16", 3, "hình học nút radio hinh hoc nut radio", "button geometric radio", "button16 button geometric radio hinh hoc nut radio"),
    em!("🈴", "button17", 7, "“vượt cấp” chữ tượng hình nút tiếng nhật “vượt cấp” tiếng nhật “vuot cap” chu tuong hinh nut tieng nhat “vuot cap”", "button grade ideograph", "button17 button grade ideograph “vuot cap” chu"),
    em!("🆘", "button18", 7, "nút sos sos trợ giúp nut sos sos tro giup", "button help sos", "button18 button help sos nut sos sos tro giup nut "),
    em!("🈁", "button19", 7, "“tại đây” katakana nút tiếng nhật “tại đây” tiếng nhật “tai day” katakana nut tieng nhat “tai day”", "button here japanese", "button19 button here japanese “tai day” kataka"),
    em!("🆒", "button2", 7, "cool mát nút cool cool mat nut cool", "button cool", "button2 button cool cool mat nut cool cool mat nut"),
    em!("🈵", "button20", 7, "“hết phòng” chữ tượng hình nút &quot;hết phòng&quot; bằng tiếng nhật nút tiếng nhật “hết phòng” tiếng nhật “het phong” chu tuong hinh nut &quot;het phong&quot; bang tieng nhat", "button ideograph japanese", "button20 button ideograph japanese “het phong”"),
    em!("🈲", "button21", 7, "“bị cấm” chữ tượng hình nút tiếng nhật “bị cấm” tiếng nhật “bi cam” chu tuong hinh nut tieng nhat “bi cam”", "button ideograph japanese", "button21 button ideograph japanese “bi cam” ch"),
    em!("🈯", "button22", 7, "“đặt trước” chữ tượng hình nút tiếng nhật “đặt trước” tiếng nhật “dat truoc” chu tuong hinh nut tieng nhat “dat truoc”", "button ideograph japanese", "button22 button ideograph japanese “dat truoc”"),
    em!("㊙", "button23", 7, "“bí mật” chữ tượng hình nút &quot;bí mật&quot; tiếng nhật nút tiếng nhật “bí mật” tiếng nhật “bi mat” chu tuong hinh nut &quot;bi mat&quot; tieng nhat", "button ideograph japanese", "button23 button ideograph japanese “bi mat” ch"),
    em!("🈳", "button24", 7, "“còn trống” chữ tượng hình nút tiếng nhật “còn trống” tiếng nhật “con trong” chu tuong hinh nut tieng nhat “con trong”", "button ideograph japanese", "button24 button ideograph japanese “con trong”"),
    em!("🆙", "button25", 7, "dấu nút up! up dau nut up! up", "button mark up", "button25 button mark up dau nut up! up dau nut up!"),
    em!("⏹", "button26", 7, "dừng hình vuông nút dừng dung hinh vuong nut dung", "button square stop", "button26 button square stop dung hinh vuong nut du"),
    em!("🆚", "button27", 7, "đấu với nút vs vs dau voi nut vs vs", "button versus vs", "button27 button versus vs dau voi nut vs vs dau vo"),
    em!("❎", "button28", 7, "dấu dấu nhân hình vuông nút dấu gạch chéo dau dau nhan hinh vuong", "× button cross", "button28 × button cross dau dau nhan hinh vuong n"),
    em!("🆓", "button3", 7, "free nút free free nut free", "button free", "button3 button free free nut free free nut free"),
    em!("🆔", "button4", 7, "danh tính id nút id danh tinh id nut id", "button id identity", "button4 button id identity danh tinh id nut id dan"),
    em!("🆕", "button5", 7, "mới new nút new moi new nut new", "button new", "button5 button new moi new nut new moi new nut new"),
    em!("🆖", "button6", 7, "ng nút ng ng nut ng", "button ng", "button6 button ng ng nut ng ng nut ng"),
    em!("🆗", "button7", 7, "nút ok ok nut ok ok", "button ok okay", "button7 button ok okay nut ok ok nut ok ok"),
    em!("🈂", "button8", 7, "“phí dịch vụ” katakana nút tiếng nhật “phí dịch vụ” tiếng nhật “phi dich vu” katakana nut tieng nhat “phi dich vu”", "button charge japanese", "button8 button charge japanese “phi dich vu” k"),
    em!("🈚", "button9", 7, "“miễn phí” chữ tượng hình nút tiếng nhật “miễn phí” tiếng nhật “mien phi” chu tuong hinh nut tieng nhat “mien phi”", "button charge free", "button9 button charge free “mien phi” chu tuon"),
    em!("🍊", "c", 5, "hoa quả quả cam quýt hoa qua qua cam quyt", "c citrus fruit", "c c citrus fruit hoa qua qua cam quyt hoa qua qua "),
    em!("🚕", "cab", 7, "lái xe màu vàng taxi xe xe cộ lai xe mau vang taxi", "cab cabbie car", "cab cab cabbie car lai xe mau vang taxi xe xe co l"),
    em!("🚖", "cab2", 7, "taxi đang tới xe cộ taxi dang toi xe co", "cab cabbie cars", "cab2 cab cabbie cars taxi dang toi xe co taxi dang"),
    em!("🗄", "cabinet", 3, "tệp tủ tủ hồ sơ tep tu tu ho so", "cabinet file filing", "cabinet cabinet file filing tep tu tu ho so tep tu"),
    em!("🚠", "cable", 7, "cáp cáp treo trên núi núi toa trần cap cap treo tren nui nui", "cable cableway gondola", "cable cable cableway gondola cap cap treo tren nui"),
    em!("🚂", "caboose", 7, "đầu máy xe lửa động cơ đường sắt hơi nước tàu hỏa dau may xe lua dong co duong sat", "caboose engine locomotive", "caboose caboose engine locomotive dau may xe lua d"),
    em!("🌵", "cactus", 4, "cây xương rồng hạn hán sa mạc thiên nhiên thực vật cay xuong rong han han sa mac", "cactus desert drought", "cactus cactus desert drought cay xuong rong han ha"),
    em!("🍰", "cake", 5, "bánh miếng món tráng miệng ngọt banh mieng mon trang mieng", "cake dessert pastry", "cake cake dessert pastry banh mieng mon trang mien"),
    em!("🍥", "cake2", 5, "bánh bánh cá có hình xoắn bánh ngọt cá xoáy banh banh ca co hinh xoan banh ngot", "cake fish food", "cake2 cake fish food banh banh ca co hinh xoan ban"),
    em!("📅", "calendar", 2, "lịch ngày lich ngay", "calendar date", "calendar calendar date lich ngay lich ngay"),
    em!("🗓", "calendar2", 3, "gáy xoắn lịch lịch gáy xoắn gay xoan lich lich gay xoan", "calendar pad spiral", "calendar2 calendar pad spiral gay xoan lich lich g"),
    em!("📆", "calendar3", 2, "lịch quyển lịch bloc lich quyen lich bloc", "calendar tear-off", "calendar3 calendar tear-off lich quyen lich bloc l"),
    em!("🤙", "call", 6, "bàn tay bàn tay gọi cho tôi gọi điện ban tay ban tay goi cho toi goi dien", "call hand hang", "call call hand hang ban tay ban tay goi cho toi go"),
    em!("😌", "calm", 1, "mặt mặt nhẹ nhõm nhẹ nhõm mat mat nhe nhom nhe nhom", "calm face peace", "calm calm face peace mat mat nhe nhom nhe nhom mat"),
    em!("📹", "camcorder", 2, "máy quay phim máy quay video video may quay phim may quay video video", "camcorder camera tbt", "camcorder camcorder camera tbt may quay phim may q"),
    em!("🎦", "camera", 5, "bộ phim máy ảnh máy quay phim ảnh rạp chiếu phim bo phim may anh may quay", "camera cinema film", "camera camera cinema film bo phim may anh may quay"),
    em!("📸", "camera2", 2, "đèn flash máy ảnh máy ảnh có đèn flash video den flash may anh may anh co den flash", "camera flash video", "camera2 camera flash video den flash may anh may a"),
    em!("🤳", "camera3", 6, "điện thoại máy ảnh tự sướng dien thoai may anh tu suong", "camera phone selfie", "camera3 camera phone selfie dien thoai may anh tu "),
    em!("📷", "camera4", 2, "máy ảnh video may anh video", "camera photo selfie", "camera4 camera photo selfie may anh video may anh "),
    em!("🏕", "camping", 5, "cắm trại cam trai", "camping", "camping camping cam trai cam trai"),
    em!("⛺", "camping2", 1, "cắm trại lều cam trai leu", "camping tent", "camping2 camping tent cam trai leu cam trai leu"),
    em!("🥫", "can", 6, "đóng hộp hộp thực phẩm dong hop hop thuc pham", "can canned food", "can can canned food dong hop hop thuc pham dong ho"),
    em!("🗑", "can2", 3, "sọt rác sot rac", "can garbage trash", "can2 can garbage trash sot rac sot rac"),
    em!("✖", "cancel", 7, "× dấu hủy nhân x × dau huy", "× cancel multiplication", "cancel × cancel multiplication × dau huy nhan x "),
    em!("♋", "cancer", 1, "con cua cự giải cung hoàng đạo lá số tử vi con cua cu giai cung hoang dao", "cancer crab horoscope", "cancer cancer crab horoscope con cua cu giai cung "),
    em!("🦀", "cancer2", 6, "cua cung cự giải cung hoàng đạo cua cung cu giai cung hoang dao", "cancer crab zodiac", "cancer2 cancer crab zodiac cua cung cu giai cung h"),
    em!("🕎", "candelabrum", 3, "cây đèn menorah cây đèn nến giá đỡ nến tôn giáo cay den menorah cay den nen gia do nen", "candelabrum candlestick hanukkah", "candelabrum candelabrum candlestick hanukkah cay d"),
    em!("🕯", "candle", 3, "ánh sáng nến anh sang nen", "candle light", "candle candle light anh sang nen anh sang nen"),
    em!("🍬", "candy", 5, "kẹo món tráng miệng ngọt keo mon trang mieng ngot", "candy cavities dessert", "candy candy cavities dessert keo mon trang mieng n"),
    em!("🪅", "candy2", 7, "buổi tiệc kẹo kỷ niệm lễ hội lễ kỷ niệm người mexico pinata piñata buoi tiec keo ky niem", "candy celebrate celebration", "candy2 candy celebrate celebration buoi tiec keo k"),
    em!("🍭", "candy3", 5, "kẹo kẹo mút món tráng miệng ngọt keo keo mut mon trang mieng", "candy dessert food", "candy3 candy dessert food keo keo mut mon trang mi"),
    em!("🍈", "cantaloupe", 5, "dưa hoa quả dua hoa qua", "cantaloupe fruit melon", "cantaloupe cantaloupe fruit melon dua hoa qua dua "),
    em!("👲", "cap", 2, "đàn ông mũ mũ khang hy người đàn ông đội mũ trung quốc dan ong mu mu khang hy", "cap chinese gua", "cap cap chinese gua dan ong mu mu khang hy nguoi d"),
    em!("🎓", "cap2", 5, "cái mũ lễ kỷ niệm mũ tốt nghiệp quần áo tốt nghiệp cai mu le ky niem mu tot nghiep", "cap celebration clothing", "cap2 cap celebration clothing cai mu le ky niem mu"),
    em!("♑", "capricorn", 1, "con dê cung hoàng đạo lá số tử vi ma kết con de cung hoang dao la so tu vi", "capricorn goat horoscope", "capricorn capricorn goat horoscope con de cung hoa"),
    em!("🫣", "captivated", 7, "mặt hé mắt nhìn trộm nhìn chằm chằm nhìn lén nhìn trộm quyến rũ mat he mat nhin trom nhin cham cham nhin len", "captivated embarrass eye", "captivated captivated embarrass eye mat he mat nhi"),
    em!("🚓", "car", 7, "cảnh sát tuần tra xe cảnh sát xe hơi canh sat tuan tra xe canh sat", "5–0 car cops", "car 5–0 car cops canh sat tuan tra xe canh sat x"),
    em!("🛞", "car2", 7, "bánh xe hình tròn lốp xe xoay banh xe hinh tron lop xe", "car circle tire", "car2 car circle tire banh xe hinh tron lop xe xoay"),
    em!("🚚", "car3", 7, "giao hàng xe tải xe tải giao hàng giao hang xe tai xe tai giao hang", "car delivery drive", "car3 car delivery drive giao hang xe tai xe tai gi"),
    em!("🚙", "car4", 7, "giải trí ô tô tiện ích thể thao xe cộ xe thể thao đa dụng giai tri o to tien ich the thao", "car drive recreational", "car4 car drive recreational giai tri o to tien ich"),
    em!("🚃", "car5", 7, "điện đường sắt tàu điện tàu hỏa toa tàu xe hơi dien duong sat tau dien", "car electric railway", "car5 car electric railway dien duong sat tau dien "),
    em!("🚞", "car6", 7, "đường ray leo núi đường sắt núi toa xe duong ray leo nui duong sat nui", "car mountain railway", "car6 car mountain railway duong ray leo nui duong "),
    em!("🚔", "car7", 7, "cảnh sát đang tới xe cảnh sát đang tới xe hơi canh sat dang toi xe canh sat dang toi", "car oncoming police", "car7 car oncoming police canh sat dang toi xe canh"),
    em!("🏎", "car8", 5, "đua xe xe xe đua dua xe xe xe dua", "car racing zoom", "car8 car racing zoom dua xe xe xe dua dua xe xe xe"),
    em!("🎴", "card", 5, "hoa kiểu nhật bản quân bài hình hoa thiệp trò chơi hoa kieu nhat ban quan bai hinh hoa", "card cards flower", "card card cards flower hoa kieu nhat ban quan bai "),
    em!("📇", "card10", 2, "chỉ mục chỉ mục thẻ hộp danh thiếp thẻ chi muc chi muc the hop danh thiep", "card index old", "card10 card index old chi muc chi muc the hop danh"),
    em!("🟥", "card11", 7, "hình vuông hình vuông màu đỏ màu đỏ ô vuông hinh vuong hinh vuong mau do mau do", "card penalty red", "card11 card penalty red hinh vuong hinh vuong mau "),
    em!("🟨", "card12", 7, "hình vuông hình vuông màu vàng màu vàng ô vuông hinh vuong hinh vuong mau vang mau vang", "card penalty square", "card12 card penalty square hinh vuong hinh vuong m"),
    em!("♣", "card2", 1, "bài bộ bài nhép bộ nhép trò chơi bai bo bai nhep bo nhep", "card club clubs", "card2 card club clubs bai bo bai nhep bo nhep tro "),
    em!("🪪", "card3", 7, "bảo mật căn cước công dân cccd chứng minh nhân dân cmnd giấy phép thẻ nhận dạng bao mat can cuoc cong dan cccd", "card credentials document", "card3 card credentials document bao mat can cuoc c"),
    em!("🪧", "card4", 7, "bảng bảng hiệu biển hiệu cọc phản đối thẻ thể hiện thông báo bang bang hieu bien hieu", "card demonstration notice", "card4 card demonstration notice bang bang hieu bie"),
    em!("♦", "card5", 1, "bài bộ bài rô bộ rô trò chơi bai bo bai ro bo ro", "card diamond game", "card5 card diamond game bai bo bai ro bo ro tro ch"),
    em!("🗂", "card6", 3, "chỉ mục dụng cụ chia dụng cụ chia chỉ mục thẻ thẻ chi muc dung cu chia dung cu chia chi muc the", "card dividers index", "card6 card dividers index chi muc dung cu chia dun"),
    em!("♥", "card7", 1, "bài bộ bài cơ bộ cơ trò chơi bai bo bai co bo co", "card emotion game", "card7 card emotion game bai bo bai co bo co tro ch"),
    em!("🃏", "card8", 7, "lá bài quân phăng teo trò chơi la bai quan phang teo tro choi", "card game joker", "card8 card game joker la bai quan phang teo tro ch"),
    em!("♠", "card9", 1, "bài bộ bài bích bộ bích trò chơi bai bo bai bich bo bich", "card game spade", "card9 card game spade bai bo bai bich bo bich tro "),
    em!("💛", "cardiac", 2, "cảm xúc màu vàng trái tim trái tim màu vàng yêu cam xuc mau vang trai tim", "143 cardiac emotion", "cardiac 143 cardiac emotion cam xuc mau vang trai "),
    em!("🎠", "carousel", 5, "đu quay ngựa giải trí ngựa du quay ngua giai tri ngua", "carousel entertainment horse", "carousel carousel entertainment horse du quay ngua"),
    em!("🎏", "carp", 5, "cá chép cờ cá chép cờ dải lễ kỷ niệm ca chep co ca chep co dai", "carp celebration streamer", "carp carp celebration streamer ca chep co ca chep "),
    em!("🪚", "carpenter", 7, "cắt cưa cưa mộc dụng cụ gỗ xẻ thợ mộc cat cua cua moc", "carpenter carpentry cut", "carpenter carpenter carpentry cut cat cua cua moc "),
    em!("🥕", "carrot", 6, "cà rốt thức ăn thực vật ca rot thuc an thuc vat", "carrot food vegetable", "carrot carrot food vegetable ca rot thuc an thuc v"),
    em!("🛒", "cart", 7, "mua hàng xe đẩy xe mua hàng mua hang xe day xe mua hang", "cart shopping trolley", "cart cart shopping trolley mua hang xe day xe mua "),
    em!("🎰", "casino", 5, "cờ bạc khe máy giật xèng trò chơi co bac khe may giat xeng", "casino gamble gambling", "casino casino gamble gambling co bac khe may giat "),
    em!("🥘", "casserole", 6, "chảo chảo thức ăn nông nồi đất nông paella thức ăn chao chao thuc an nong noi dat", "casserole food paella", "casserole casserole food paella chao chao thuc an "),
    em!("🪍", "catch", 7, "bắt bẫy lưới thu thập bat bay luoi", "catch collect mesh", "catch catch collect mesh bat bay luoi thu thap bat"),
    em!("🪝", "catch2", 7, "bắt bẫy cái móc điểm bán hàng đường cong móc bat bay cai moc", "catch crook curve", "catch2 catch crook curve bat bay cai moc diem ban "),
    em!("🫌", "caterpillar", 7, "biến đổi côn trùng di cư hoá bướm hy vọng mỏng manh sâu bướm thay đổi bien doi con trung di cu", "caterpillar change fragile", "caterpillar caterpillar change fragile bien doi co"),
    em!("😦", "caught", 1, "mặt mặt cau miệng há miệng mở nhăn mặt mat mat cau mieng ha mieng", "caught face frown", "caught caught face frown mat mat cau mieng ha mien"),
    em!("⚠", "caution", 1, "cảnh báo thận trọng canh bao than trong", "caution warning", "caution caution warning canh bao than trong canh b"),
    em!("🥂", "celebrate", 6, "chạm cốc chúc mừng cốc đồ uống tiếng keng cham coc chuc mung coc", "celebrate clink clinking", "celebrate celebrate clink clinking cham coc chuc m"),
    em!("🎅", "celebration", 5, "cha claus giáng sinh lễ kỷ niệm ông già noel ông già noen santa cha claus giang sinh", "celebration christmas claus", "celebration celebration christmas claus cha claus "),
    em!("🎀", "celebration10", 5, "lễ kỷ niệm ruy băng le ky niem ruy bang", "celebration ribbon", "celebration10 celebration ribbon le ky niem ruy ba"),
    em!("🤶", "celebration2", 6, "bà già noel giáng sinh mẹ mẹ giáng sinh ba gia noel giang sinh me", "celebration christmas claus", "celebration2 celebration christmas claus ba gia no"),
    em!("🎄", "celebration3", 5, "cây cây thông noel giáng sinh lễ kỷ niệm cay cay thong noel giang sinh", "celebration christmas tree", "celebration3 celebration christmas tree cay cay th"),
    em!("🎑", "celebration4", 5, "kỷ niệm lễ kỷ niệm lễ ngắm trăng mặt trăng ky niem le ky niem le ngam trang", "celebration ceremony moon", "celebration4 celebration ceremony moon ky niem le "),
    em!("🎌", "celebration5", 5, "bắt chéo cờ bắt chéo gạch chéo kiểu nhật bản lễ kỷ niệm bat cheo co bat cheo gach cheo", "celebration cross crossed", "celebration5 celebration cross crossed bat cheo co"),
    em!("🎎", "celebration6", 5, "búp bê búp bê nhật bản kiểu nhật bản lễ hội lễ kỷ niệm bup be bup be nhat ban kieu nhat ban", "celebration doll dolls", "celebration6 celebration doll dolls bup be bup be "),
    em!("🙌", "celebration7", 1, "cử chỉ hai bàn tay giơ lên hoan hô lễ kỷ niệm nâng lên tay cu chi hai ban tay gio len hoan ho", "celebration gesture hand", "celebration7 celebration gesture hand cu chi hai b"),
    em!("🎃", "celebration8", 5, "đèn lồng đèn lồng bí ngô halloween lễ hội lồng lồng đèn bí ngô den long den long bi ngo halloween", "celebration halloween jack", "celebration8 celebration halloween jack den long d"),
    em!("🎗", "celebration9", 5, "lễ kỷ niệm lời nhắc ruy băng ruy băng nhắc nhở le ky niem loi nhac ruy bang", "celebration reminder ribbon", "celebration9 celebration reminder ribbon le ky nie"),
    em!("📳", "cell", 2, "chế độ chế độ rung di động điện thoại điện thoại di động rung che do che do rung di dong", "cell communication mobile", "cell cell communication mobile che do che do rung "),
    em!("📱", "cell2", 2, "di động điện thoại điện thoại di động di dong dien thoai dien thoai di dong", "cell communication mobile", "cell2 cell communication mobile di dong dien thoai"),
    em!("📵", "cell3", 2, "cấm cấm điện thoại di động di động điện thoại điện thoại di động không cam cam dien thoai di dong di dong", "cell forbidden mobile", "cell3 cell forbidden mobile cam cam dien thoai di "),
    em!("📴", "cell4", 2, "di động điện thoại tắt tắt điện thoại di động di dong dien thoai tat", "cell mobile off", "cell4 cell mobile off di dong dien thoai tat tat d"),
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
    em!("📈", "chart2", 2, "biểu đồ biểu đồ tăng đồ thị tăng lên tăng trưởng xu hướng bieu do bieu do tang do thi", "chart data graph", "chart2 chart data graph bieu do bieu do tang do th"),
    em!("✅", "check", 7, "✓ chọn dấu dấu chọn đậm màu trắng dấu tích nút ✓ chon dau done yes", "✓ button check", "check ✓ button check ✓ chon dau dau chon dam m"),
    em!("✔", "check2", 7, "✓ chọn dấu dấu kiểm dấu tích ✓ chon dau", "✓ check checked", "check2 ✓ check checked ✓ chon dau dau kiem dau"),
    em!("🏁", "checkered", 5, "ca rô chiến thắng cờ ô vuông cuộc đua thể thao ca ro chien thang co o vuong", "checkered chequered finish", "checkered checkered chequered finish ca ro chien t"),
    em!("😀", "cheerful", 1, "cười toe toét mặt mặt cười toe toét cuoi toe toet mat mat cuoi toe toet", "cheerful cheery face", "cheerful cheerful cheery face cuoi toe toet mat ma"),
    em!("📣", "cheering", 2, "cổ vũ loa phóng thanh co vu loa phong thanh", "cheering megaphone sound", "cheering cheering megaphone sound co vu loa phong "),
    em!("🫕", "cheese", 7, "lẩu phô mai nấu chảy nồi phô mai sô cô la thức ăn trượt tuyết lau pho mai nau chay noi", "cheese chocolate fondue", "cheese cheese chocolate fondue lau pho mai nau cha"),
    em!("🍕", "cheese2", 5, "bánh pizza lát phô mai banh pizza lat pho mai", "cheese food hungry", "cheese2 cheese food hungry banh pizza lat pho mai "),
    em!("🧀", "cheese3", 6, "miếng pho mát phô mai mieng pho mat pho mai", "cheese wedge", "cheese3 cheese wedge mieng pho mat pho mai mieng p"),
    em!("🔪", "chef", 3, "dao dao làm bếp dụng cụ hocho nấu nướng vũ khí dao dao lam bep dung cu", "chef cooking hocho", "chef chef cooking hocho dao dao lam bep dung cu ho"),
    em!("🧪", "chemist", 6, "hóa học khoa học nhà hóa học ống nghiệm phòng thí nghiệm thí nghiệm hoa hoc khoa hoc nha hoa hoc", "chemist chemistry experiment", "chemist chemist chemistry experiment hoa hoc khoa "),
    em!("♟", "chess", 1, "bịp cờ quân tốt thí tốt tốt bip co quan tot", "chess dupe expendable", "chess chess dupe expendable bip co quan tot thi to"),
    em!("🧆", "chickpea", 6, "đậu hồi falafel thịt viên dau hoi falafel thit vien", "chickpea falafel meatball", "chickpea chickpea falafel meatball dau hoi falafel"),
    em!("🚸", "child", 7, "cho người đi bộ đi qua giao thông qua đường cho trẻ em trẻ em cho nguoi di bo di qua giao thong", "child children crossing", "child child children crossing cho nguoi di bo di q"),
    em!("👪", "child2", 2, "gia đình trẻ em gia dinh tre em", "child family", "child2 child family gia dinh tre em gia dinh tre e"),
    em!("🍪", "chip", 5, "bánh quy món tráng miệng ngọt banh quy mon trang mieng ngot", "chip chocolate cookie", "chip chip chocolate cookie banh quy mon trang mien"),
    em!("🥩", "chop", 6, "bít tết sườn sườn cừu sườn lợn tảng thịt bit tet suon suon cuu", "chop cut lambchop", "chop chop cut lambchop bit tet suon suon cuu suon "),
    em!("🥢", "chopsticks", 6, "đũa dua", "chopsticks hashi jeotgarak", "chopsticks chopsticks hashi jeotgarak dua dua"),
    em!("✝", "christ", 7, "chữ thập cơ đốc thánh giá la-tinh tôn giáo chu thap co doc thanh gia la-tinh", "christ christian cross", "christ christ christian cross chu thap co doc than"),
    em!("☦", "christian", 1, "cơ đốc thập giá thập giá chính thống giáo tôn giáo co doc thap gia thap gia chinh thong giao", "christian cross orthodox", "christian christian cross orthodox co doc thap gia"),
    em!("🌲", "christmas", 4, "cây cây thông cây thường xanh giáng sinh rừng cay cay thong cay thuong xanh", "christmas evergreen forest", "christmas christmas evergreen forest cay cay thong"),
    em!("◉", "cicles", 7, "dấu chấm trong vòng tròn hình tròn đồng tâm đặc hình tròn rỗng chứa hình tròn đặc mắt cá quận dau cham trong vong tron hinh tron dong tam dac hinh tron rong chua hinh tron dac", "cicles circle circled", "cicles cicles circle circled dau cham trong vong t"),
    em!("🚬", "cigarette", 7, "hút thuốc thuốc lá hut thuoc thuoc la", "cigarette smoking", "cigarette cigarette smoking hut thuoc thuoc la hut"),
    em!("🎞", "cinema", 5, "khung khung hình phim phim rạp chiếu phim khung khung hinh phim phim", "cinema film frames", "cinema cinema film frames khung khung hinh phim ph"),
    em!("📽", "cinema2", 2, "máy chiếu máy chiếu phim phim rạp chiếu phim video may chieu may chieu phim phim", "cinema film movie", "cinema2 cinema film movie may chieu may chieu phim"),
    em!("◎", "circle", 7, "đích hình tròn đồng tâm hình tròn kép dich hinh tron dong tam hinh tron kep", "circle circles concentric", "circle circle circles concentric dich hinh tron do"),
    em!("◗", "circle10", 7, "nửa hình tròn bên phải đặc nua hinh tron ben phai dac", "circle filled half", "circle10 circle filled half nua hinh tron ben phai"),
    em!("◓", "circle11", 7, "hình tròn nửa trên đặc hinh tron nua tren dac", "circle filled half", "circle11 circle filled half hinh tron nua tren dac"),
    em!("◔", "circle12", 7, "hình tròn góc phần tư phía trên bên phải đặc hinh tron goc phan tu phia tren ben phai dac", "circle filled quadrant", "circle12 circle filled quadrant hinh tron goc phan"),
    em!("🔴", "circle13", 3, "đỏ hình học hình tròn hình tròn màu đỏ do hinh hoc hinh tron", "circle geometric red", "circle13 circle geometric red do hinh hoc hinh tro"),
    em!("⚪", "circle14", 1, "hình học hình tròn hình tròn màu trắng hinh hoc hinh tron hinh tron mau trang", "circle geometric white", "circle14 circle geometric white hinh hoc hinh tron"),
    em!("🟢", "circle15", 7, "hình tròn hình tròn màu xanh lá cây màu xanh lá cây vòng tròn xanh lá xanh lục hinh tron hinh tron mau xanh la cay mau xanh la cay", "circle green", "circle15 circle green hinh tron hinh tron mau xanh"),
    em!("◡", "circle16", 7, "nửa hình tròn dưới nua hinh tron duoi", "circle half lower", "circle16 circle half lower nua hinh tron duoi nua "),
    em!("◠", "circle17", 7, "nửa hình tròn trên nua hinh tron tren", "circle half upper", "circle17 circle half upper nua hinh tron tren nua "),
    em!("⭕", "circle18", 3, "o vòng tròn vòng tròn lớn đậm o vong tron vong tron lon dam", "circle heavy hollow", "circle18 circle heavy hollow o vong tron vong tron"),
    em!("◯", "circle19", 7, "chấm rỗng lớn hình tròn vòng tròn cham rong lon hinh tron vong tron", "circle hollow large", "circle19 circle hollow large cham rong lon hinh tr"),
    em!("◙", "circle2", 7, "hình tròn rỗng ngược hình vuông đặc chứa hình tròn rỗng hinh tron rong nguoc hinh vuong dac chua hinh tron rong", "circle containing filled", "circle2 circle containing filled hinh tron rong ng"),
    em!("◷", "circle20", 7, "hình tròn rỗng với góc phần tư phía trên bên phải hinh tron rong voi goc phan tu phia tren ben phai", "circle hollow quadrant", "circle20 circle hollow quadrant hinh tron rong voi"),
    em!("○", "circle21", 7, "chấm rỗng hình tròn vòng tròn cham rong hinh tron vong tron", "circle hollow ring", "circle21 circle hollow ring cham rong hinh tron vo"),
    em!("🟠", "circle22", 7, "da cam hình tròn hình tròn màu cam màu cam vòng tròn da cam hinh tron hinh tron mau cam", "circle orange", "circle22 circle orange da cam hinh tron hinh tron "),
    em!("🟣", "circle23", 7, "hình tròn hình tròn màu tím màu tím tía vòng tròn hinh tron hinh tron mau tim mau tim", "circle purple", "circle23 circle purple hinh tron hinh tron mau tim"),
    em!("🟡", "circle24", 7, "hình tròn hình tròn màu vàng màu vàng vòng tròn hinh tron hinh tron mau vang mau vang", "circle yellow", "circle24 circle yellow hinh tron hinh tron mau van"),
    em!("◌", "circle3", 7, "hình tròn chấm chấm hinh tron cham cham", "circle dotted", "circle3 circle dotted hinh tron cham cham hinh tro"),
    em!("◍", "circle4", 7, "hình tròn có sọc dọc hinh tron co soc doc", "circle fill vertical", "circle4 circle fill vertical hinh tron co soc doc "),
    em!("●", "circle5", 7, "chấm tròn hình tròn cham tron hinh tron", "circle filled", "circle5 circle filled cham tron hinh tron cham tro"),
    em!("◐", "circle6", 7, "hình tròn nửa trái đặc hinh tron nua trai dac", "circle filled half", "circle6 circle filled half hinh tron nua trai dac "),
    em!("◖", "circle7", 7, "nửa hình tròn bên trái đặc nua hinh tron ben trai dac", "circle filled half", "circle7 circle filled half nua hinh tron ben trai "),
    em!("◒", "circle8", 7, "hình tròn nửa dưới đặc hinh tron nua duoi dac", "circle filled half", "circle8 circle filled half hinh tron nua duoi dac "),
    em!("◑", "circle9", 7, "hình tròn nửa phải đặc hinh tron nua phai dac", "circle filled half", "circle9 circle filled half hinh tron nua phai dac "),
    em!("🎪", "circus", 5, "lều lều rạp xiếc rạp xiếc leu leu rap xiec rap xiec", "circus tent", "circus circus tent leu leu rap xiec rap xiec leu l"),
    em!("🍋", "citrus", 5, "chanh chanh tây chua họ cam quýt hoa quả chanh chanh tay chua", "citrus fruit lemon", "citrus citrus fruit lemon chanh chanh tay chua ho "),
    em!("🏙", "city", 5, "khung cảnh thành phố thành phố khung canh thanh pho thanh pho", "city cityscape", "city city cityscape khung canh thanh pho thanh pho"),
    em!("🪭", "clack", 7, "e thẹn làm mát múa nóng quạt quạt giấy tán tỉnh vỗ cánh e then lam mat mua", "clack clap cool", "clack clack clap cool e then lam mat mua nong quat"),
    em!("🗜", "clamp", 3, "cái kẹp cặp dụng cụ nén cai kep cap dung cu", "clamp compress tool", "clamp clamp compress tool cai kep cap dung cu nen "),
    em!("👏", "clap", 2, "hai bàn tay đang vỗ tay vỗ tay hai ban tay dang vo tay vo tay votay", "applause approval awesome", "clap applause approval awesome hai ban tay dang vo"),
    em!("🧐", "classy", 6, "giàu có mặt với kính một mắt ngột ngạt thượng lưu giau co mat voi kinh mot mat ngot ngat", "classy face fancy", "classy classy face fancy giau co mat voi kinh mot "),
    em!("✊", "clenched", 7, "cú đấm đoàn kết nắm đấm giơ lên nắm tay siết chặt tay cu dam doan ket nam dam gio len", "clenched fist hand", "clenched clenched fist hand cu dam doan ket nam da"),
    em!("🧗", "climb", 6, "leo núi leo trèo người đang leo núi người leo trèo người phụ nữ leo núi nhà leo núi núi leo nui leo treo nguoi dang leo nui", "climb climber climbing", "climb climb climber climbing leo nui leo treo nguo"),
    em!("🪜", "climb2", 7, "bậc thang leo trèo nấc thang bac thang leo treo nac", "climb ladder rung", "climb2 climb ladder rung bac thang leo treo nac th"),
    em!("📋", "clipboard", 2, "bảng ghi nhớ ghi chú việc cần làm bang ghi nho ghi chu viec can lam", "clipboard do list", "clipboard clipboard do list bang ghi nho ghi chu v"),
    em!("🕙", "clock", 3, "00 10 10:00 đồng hồ giờ mười 00 10 10:00", "0 10 10:00", "clock 0 10 10:00 00 10 10:00 dong ho gio muoi 00 1"),
    em!("🕑", "clock10", 3, "00 2 2:00 đồng hồ giờ hai giờ 00 2 2:00", "2 2:00 clock", "clock10 2 2:00 clock 00 2 2:00 dong ho gio hai gio"),
    em!("🕝", "clock11", 3, "2 2:30 ba mươi đồng hồ hai hai giờ ba mươi phút 2 2:30 ba muoi", "2 2:30 30", "clock11 2 2:30 30 2 2:30 ba muoi dong ho hai hai g"),
    em!("🕒", "clock12", 3, "00 3 3:00 ba đồng hồ giờ 00 3 3:00", "3 3:00 clock", "clock12 3 3:00 clock 00 3 3:00 ba dong ho gio 00 3"),
    em!("🕞", "clock13", 3, "3 3:30 ba ba giờ ba mươi phút ba mươi đồng hồ 3 3:30 ba", "3 3:30 30", "clock13 3 3:30 30 3 3:30 ba ba gio ba muoi phut ba"),
    em!("🕟", "clock14", 3, "4 4:30 ba mươi bốn bốn giờ ba mươi phút đồng hồ 4 4:30 ba muoi", "30 4 4:30", "clock14 30 4 4:30 4 4:30 ba muoi bon bon gio ba mu"),
    em!("🕠", "clock15", 3, "5 5:30 ba mươi đồng hồ năm năm giờ ba mươi phút 5 5:30 ba muoi", "30 5 5:30", "clock15 30 5 5:30 5 5:30 ba muoi dong ho nam nam g"),
    em!("🕡", "clock16", 3, "6 6:30 ba mươi đồng hồ sáu sáu giờ ba mươi phút 6 6:30 ba muoi", "30 6 6:30", "clock16 30 6 6:30 6 6:30 ba muoi dong ho sau sau g"),
    em!("🕢", "clock17", 3, "7 7:30 ba mươi bảy bảy giờ ba mươi phút đồng hồ 7 7:30 ba muoi", "30 7 7:30", "clock17 30 7 7:30 7 7:30 ba muoi bay bay gio ba mu"),
    em!("🕣", "clock18", 3, "8 8:30 ba mươi đồng hồ tám tám giờ ba mươi phút 8 8:30 ba muoi", "30 8 8:30", "clock18 30 8 8:30 8 8:30 ba muoi dong ho tam tam g"),
    em!("🕤", "clock19", 3, "9 9:30 ba mươi chín chín giờ ba mươi chín giờ ba mươi phút đồng hồ 9 9:30 ba muoi", "30 9 9:30", "clock19 30 9 9:30 9 9:30 ba muoi chin chin gio ba "),
    em!("🕖", "clock2", 3, "00 7 7:00 bảy đồng hồ giờ 00 7 7:00", "0 7 7:00", "clock2 0 7 7:00 00 7 7:00 bay dong ho gio 00 7 7:0"),
    em!("🕓", "clock20", 3, "00 4 4:00 bốn đồng hồ giờ 00 4 4:00", "4 4:00 clock", "clock20 4 4:00 clock 00 4 4:00 bon dong ho gio 00 "),
    em!("🕔", "clock21", 3, "00 5 5:00 đồng hồ giờ năm 00 5 5:00", "5 5:00 clock", "clock21 5 5:00 clock 00 5 5:00 dong ho gio nam 00 "),
    em!("🕕", "clock22", 3, "00 6 6:00 đồng hồ giờ sáu 00 6 6:00", "6 6:00 clock", "clock22 6 6:00 clock 00 6 6:00 dong ho gio sau 00 "),
    em!("🕗", "clock23", 3, "00 8 8:00 đồng hồ giờ tám 00 8 8:00", "8 8:00 clock", "clock23 8 8:00 clock 00 8 8:00 dong ho gio tam 00 "),
    em!("🕘", "clock24", 3, "00 9 9:00 chín đồng hồ giờ 00 9 9:00", "9 9:00 clock", "clock24 9 9:00 clock 00 9 9:00 chin dong ho gio 00"),
    em!("🕰", "clock25", 3, "đồng hồ đồng hồ để bàn thời gian dong ho dong ho de ban thoi gian", "clock mantelpiece time", "clock25 clock mantelpiece time dong ho dong ho de "),
    em!("⏱", "clock26", 7, "đồng hồ đồng hồ bấm giờ thời gian dong ho dong ho bam gio thoi gian", "clock stopwatch time", "clock26 clock stopwatch time dong ho dong ho bam g"),
    em!("⌚", "clock27", 7, "đồng hồ đồng hồ đeo tay thời gian dong ho dong ho deo tay thoi gian", "clock time watch", "clock27 clock time watch dong ho dong ho deo tay t"),
    em!("⏲", "clock28", 7, "đồng hồ đồng hồ hẹn giờ dong ho dong ho hen gio", "clock timer", "clock28 clock timer dong ho dong ho hen gio dong h"),
    em!("🕐", "clock3", 3, "00 1 1:00 đồng hồ giờ một 00 1 1:00", "1 1:00 clock", "clock3 1 1:00 clock 00 1 1:00 dong ho gio mot 00 1"),
    em!("🕜", "clock4", 3, "1 1:30 ba mươi đồng hồ một một giờ ba mươi phút 1 1:30 ba muoi", "1 1:30 30", "clock4 1 1:30 30 1 1:30 ba muoi dong ho mot mot gi"),
    em!("🕥", "clock5", 3, "10 10:30 ba mươi đồng hồ mười mười giờ ba mươi phút 10 10:30 ba muoi", "10 10:30 30", "clock5 10 10:30 30 10 10:30 ba muoi dong ho muoi m"),
    em!("🕚", "clock6", 3, "00 11 11:00 đồng hồ giờ mười một mười một giờ 00 11 11:00", "11 11:00 clock", "clock6 11 11:00 clock 00 11 11:00 dong ho gio muoi"),
    em!("🕦", "clock7", 3, "11 11:30 ba mươi đồng hồ mười một mười một giờ ba mươi phút 11 11:30 ba muoi", "11 11:30 30", "clock7 11 11:30 30 11 11:30 ba muoi dong ho muoi m"),
    em!("🕛", "clock8", 3, "00 12 12:00 đồng hồ giờ mười hai mười hai giờ 00 12 12:00", "12 12:00 clock", "clock8 12 12:00 clock 00 12 12:00 dong ho gio muoi"),
    em!("🕧", "clock9", 3, "12 12:30 ba mươi đồng hồ mười hai mười hai giờ ba mươi mười hai giờ ba mươi phút 12 12:30 ba muoi", "12 12:30 30", "clock9 12 12:30 30 12 12:30 ba muoi dong ho muoi h"),
    em!("😓", "close", 1, "lạnh mặt mặt chán nản với mồ hôi mồ hôi lanh mat mat chan nan voi mo hoi", "close cold downcast", "close close cold downcast lanh mat mat chan nan vo"),
    em!("😙", "closed", 1, "cười hôn mắt mặt cuoi hon mat", "143 closed date", "closed 143 closed date cuoi hon mat mat cuoi hon m"),
    em!("🌂", "closed2", 4, "chiếc ô mưa ô đã đóng quần áo chiec o mua o da dong", "closed clothing rain", "closed2 closed clothing rain chiec o mua o da dong"),
    em!("📫", "closed3", 2, "đóng hòm thư hộp thư hộp thư được đóng với lá cờ đứng thư dong hom thu hop thu", "closed communication flag", "closed3 closed communication flag dong hom thu hop"),
    em!("😝", "closed4", 1, "hương vị kinh khủng lưỡi mắt mặt mặt thè lưỡi mắt nhắm chặt huong vi kinh khung luoi", "closed eye eyes", "closed4 closed eye eyes huong vi kinh khung luoi m"),
    em!("😆", "closed5", 1, "cười cười ngặt nghẽo cười ngoác miệng cười như được mùa cười to hài lòng mặt mặt cười miệng há mắt nhắm chặt miệng cuoi cuoi ngat ngheo cuoi ngoac mieng", "closed eyes face", "closed5 closed eyes face cuoi cuoi ngat ngheo cuoi"),
    em!("📪", "closed6", 2, "đóng hòm thư hộp thư hộp thư được đóng với lá cờ nằm ngang nằm ngang thư dong hom thu hop thu", "closed flag lowered", "closed6 closed flag lowered dong hom thu hop thu h"),
    em!("🔒", "closed7", 3, "đóng khóa riêng tư dong khoa rieng tu", "closed lock locked", "closed7 closed lock locked dong khoa rieng tu dong"),
    em!("👛", "clothes", 2, "đồng tiền quần áo tiền xu ví dong tien quan ao tien xu", "clothes clothing coin", "clothes clothes clothing coin dong tien quan ao ti"),
    em!("👗", "clothes2", 2, "mua sắm quần áo váy mua sam quan ao vay", "clothes clothing dress", "clothes2 clothes clothing dress mua sam quan ao va"),
    em!("👠", "clothes3", 2, "giày giày cao gót gót chân phụ nữ quần áo giay giay cao got got chan", "clothes clothing dress", "clothes3 clothes clothing dress giay giay cao got "),
    em!("🎩", "clothes4", 5, "cái mũ đầu mũ chóp cao quần áo cai mu dau mu chop cao", "clothes clothing fancy", "clothes4 clothes clothing fancy cai mu dau mu chop"),
    em!("👒", "clothes5", 2, "cái mũ mũ phụ nữ phụ nữ quần áo cai mu mu phu nu phu nu", "clothes clothing garden", "clothes5 clothes clothing garden cai mu mu phu nu "),
    em!("🥼", "clothes6", 6, "áo phòng thí nghiệm bác sĩ nhà khoa học thí nghiệm ao phong thi nghiem bac si nha khoa hoc", "clothes coat doctor", "clothes6 clothes coat doctor ao phong thi nghiem b"),
    em!("👘", "clothing", 2, "kimono quần áo kimono quan ao", "clothing comfortable kimono", "clothing clothing comfortable kimono kimono quan a"),
    em!("👑", "clothing2", 2, "gia đình hoàng gia nữ hoàng quần áo vua vương miện gia dinh hoang gia nu hoang quan ao", "clothing crown family", "clothing2 clothing crown family gia dinh hoang gia"),
    em!("🥻", "clothing3", 6, "đầm quần áo sari trang phục váy xari dam quan ao sari", "clothing dress sari", "clothing3 clothing dress sari dam quan ao sari tra"),
    em!("☔", "clothing4", 1, "cái ô với những giọt nước mưa chiếc ô mưa ô che mưa quần áo rơi cai o voi nhung giot nuoc mua chiec o mua", "clothing drop drops", "clothing4 clothing drop drops cai o voi nhung giot"),
    em!("👔", "clothing5", 2, "áo sơ mi cà vạt quần áo trang trọng ao so mi ca vat quan ao", "clothing employed necktie", "clothing5 clothing employed necktie ao so mi ca va"),
    em!("👓", "clothing6", 2, "đeo kính kính mắt quần áo deo kinh kinh mat", "clothing eye eyeglasses", "clothing6 clothing eye eyeglasses deo kinh kinh ma"),
    em!("☂", "clothing7", 1, "cái ô che mưa mưa quần áo cai o che mua mua", "clothing rain umbrella", "clothing7 clothing rain umbrella cai o che mua mua"),
    em!("👡", "clothing8", 2, "giày phụ nữ quần áo xăng đan xăng đan nữ giay phu nu quan ao", "clothing sandal shoe", "clothing8 clothing sandal shoe giay phu nu quan ao"),
    em!("🌨", "cloud", 4, "đám mây với tuyết lạnh mây tuyết dam may voi tuyet lanh may", "cloud cold snow", "cloud cloud cold snow dam may voi tuyet lanh may t"),
    em!("🌫", "cloud2", 4, "mây sương mù thời tiết may suong mu thoi tiet", "cloud fog weather", "cloud2 cloud fog weather may suong mu thoi tiet ma"),
    em!("⛈", "cloud3", 1, "đám mây kèm chớp và mưa đám mây với tia chớp và mưa mây mưa sấm dam may kem chop va mua dam may voi tia chop va mua may", "cloud lightning rain", "cloud3 cloud lightning rain dam may kem chop va mu"),
    em!("🌩", "cloud4", 4, "đám mây với tia chớp mây sét thời tiết dam may voi tia chop may set", "cloud lightning weather", "cloud4 cloud lightning weather dam may voi tia cho"),
    em!("🌧", "cloud5", 4, "mây mây và mưa mưa may may va mua mua", "cloud rain weather", "cloud5 cloud rain weather may may va mua mua may m"),
    em!("🌪", "cloud6", 4, "cơn lốc lốc xoáy mây thời tiết con loc loc xoay may", "cloud tornado weather", "cloud6 cloud tornado weather con loc loc xoay may "),
    em!("☁", "cloud7", 1, "âm u đám mây mây thời tiết am u dam may may", "cloud weather", "cloud7 cloud weather am u dam may may thoi tiet am"),
    em!("🍀", "clover", 5, "4 bốn cỏ bốn lá lá cây thực vật 4 bon co bon la", "4 clover four", "clover 4 clover four 4 bon co bon la la cay thuc v"),
    em!("🤡", "clown", 6, "hề mặt he mat", "clown face", "clown clown face he mat he mat"),
    em!("🫆", "clue", 7, "danh tính dấu vân tay pháp y sự an toàn danh tinh dau van tay phap y", "clue crime detective", "clue clue crime detective danh tinh dau van tay ph"),
    em!("🧩", "clue2", 6, "đầu mối ghép hình ghép vào nhau mảnh trò ghép hình dau moi ghep hinh ghep vao nhau", "clue interlocking jigsaw", "clue2 clue interlocking jigsaw dau moi ghep hinh g"),
    em!("🗝", "clue3", 3, "chìa khóa chìa khóa cũ cũ đầu mối khóa chia khoa chia khoa cu cu", "clue key lock", "clue3 clue key lock chia khoa chia khoa cu cu dau "),
    em!("🥥", "coconut", 6, "cây dừa dừa pina colada cay dua dua pina colada", "coconut colada palm", "coconut coconut colada palm cay dua dua pina colad"),
    em!("☕", "coffee", 1, "buổi sáng cà phê caffeine chai đồ uống nóng nóng hổi trà buoi sang ca phe caffeine cafe caphe", "beverage cafe caffeine", "coffee beverage cafe caffeine buoi sang ca phe caf"),
    em!("⚰", "coffin", 1, "cái chết quan tài cai chet quan tai", "coffin dead death", "coffin coffin dead death cai chet quan tai cai che"),
    em!("⚙", "cog", 1, "bánh răng dụng cụ banh rang dung cu", "cog cogwheel gear", "cog cog cogwheel gear banh rang dung cu banh rang "),
    em!("🪙", "coin", 7, "bạc đô la đồng tiền euro giàu kho báu kim loại tiền vàng bac do la dong tien", "coin dollar euro", "coin coin dollar euro bac do la dong tien euro gia"),
    em!("🍍", "colada", 5, "dứa hoa quả nhiệt đới dua hoa qua nhiet doi", "colada fruit pina", "colada colada fruit pina dua hoa qua nhiet doi dua"),
    em!("💧", "cold", 2, "giọt nước hài hước lạnh mồ hôi rơi giot nuoc hai huoc lanh", "cold comic drop", "cold cold comic drop giot nuoc hai huoc lanh mo ho"),
    em!("🧊", "cold2", 6, "băng đá lạnh viên đá bang da lanh", "cold cube ice", "cold2 cold cube ice bang da lanh vien da bang da l"),
    em!("😅", "cold3", 1, "căng thẳng chán nản cười nhe răng hào hứng lạnh lo lắng mặt miệng mỉm cười mở mồ hôi cang thang chan nan cuoi nhe rang", "cold dejected excited", "cold3 cold dejected excited cang thang chan nan cu"),
    em!("😷", "cold4", 1, "bác sĩ lạnh mặt mặt đeo khẩu trang y tế mặt nạ ốm bac si lanh mat", "cold dentist dermatologist", "cold4 cold dentist dermatologist bac si lanh mat m"),
    em!("☃", "cold5", 1, "lạnh người tuyết tuyết lanh nguoi tuyet tuyet", "cold man snow", "cold5 cold man snow lanh nguoi tuyet tuyet lanh ng"),
    em!("⛄", "cold6", 1, "lạnh người tuyết người tuyết không có tuyết tuyết lanh nguoi tuyet nguoi tuyet khong co tuyet", "cold man snow", "cold6 cold man snow lanh nguoi tuyet nguoi tuyet k"),
    em!("🏔", "cold7", 5, "đỉnh núi phủ tuyết lạnh núi tuyết dinh nui phu tuyet lanh nui", "cold mountain snow", "cold7 cold mountain snow dinh nui phu tuyet lanh n"),
    em!("❄", "cold8", 7, "bông tuyết lạnh thời tiết tuyết bong tuyet lanh thoi tiet", "cold snow snowflake", "cold8 cold snow snowflake bong tuyet lanh thoi tie"),
    em!("📌", "collage", 2, "cái ghim đinh ghim cai ghim dinh ghim", "collage pin pushpin", "collage collage pin pushpin cai ghim dinh ghim cai"),
    em!("🤼", "combat", 6, "đấu vật đô vật giải đấu vật người chơi vật trên võ đài vật dau vat do vat giai dau vat", "combat duel grapple", "combat combat duel grapple dau vat do vat giai dau"),
    em!("☄", "comet", 1, "sao chổi vũ trụ sao choi vu tru", "comet space", "comet comet space sao choi vu tru sao choi vu tru"),
    em!("🫂", "comfort", 7, "cảm ơn hai người ôm nhau ôm tạm biệt tình bạn tình yêu xin chào cam on hai nguoi om nhau om", "comfort embrace farewell", "comfort comfort embrace farewell cam on hai nguoi "),
    em!("💠", "comic", 2, "bên trong hài hước hình học hình thoi hình thoi có chấm hình thoi có dấu chấm ben trong hai huoc hinh hoc", "comic diamond dot", "comic comic diamond dot ben trong hai huoc hinh ho"),
    em!("💫", "comic2", 2, "choáng váng hài hước ngôi sao choang vang hai huoc ngoi sao", "comic dizzy shining", "comic2 comic dizzy shining choang vang hai huoc ng"),
    em!("💦", "comic3", 2, "bắn tung tóe giọt mồ hôi giọt nước hài hước mồ hôi nước tập thể dục ban tung toe giot mo hoi giot nuoc", "comic drip droplet", "comic3 comic drip droplet ban tung toe giot mo hoi"),
    em!("💤", "comic4", 2, "buồn ngủ đang ngủ hài hước mệt ngất rồi ngủ buon ngu dang ngu hai huoc", "comic good goodnight", "comic4 comic good goodnight buon ngu dang ngu hai "),
    em!("📠", "communication", 2, "fax máy fax fax may fax", "communication fax machine", "communication communication fax machine fax may fa"),
    em!("📝", "communication2", 2, "bút chì sổ ghi nhớ but chi so ghi nho", "communication media memo", "communication2 communication media memo but chi so"),
    em!("📰", "communication3", 2, "báo tạp chí tin tức bao tap chi tin tuc", "communication news newspaper", "communication3 communication news newspaper bao ta"),
    em!("📟", "communication4", 2, "máy nhắn tin may nhan tin", "communication pager", "communication4 communication pager may nhan tin ma"),
    em!("📞", "communication5", 2, "điện thoại ống nghe ống nghe điện thoại bàn dien thoai ong nghe ong nghe dien thoai ban", "communication phone receiver", "communication5 communication phone receiver dien t"),
    em!("🧭", "compass", 6, "điều hướng định hướng la bàn từ tính dieu huong dinh huong la ban", "compass direction magnetic", "compass compass direction magnetic dieu huong dinh"),
    em!("🖥", "computer", 3, "màn hình máy tính máy tính để bàn man hinh may tinh may tinh de ban", "computer desktop monitor", "computer computer desktop monitor man hinh may tin"),
    em!("💾", "computer2", 2, "đĩa máy tính mềm dia may tinh mem", "computer disk floppy", "computer2 computer disk floppy dia may tinh mem di"),
    em!("💽", "computer3", 2, "đĩa đĩa máy tính đĩa mini máy tính quang học dia dia may tinh dia mini", "computer disk minidisk", "computer3 computer disk minidisk dia dia may tinh "),
    em!("⌨", "computer4", 7, "bàn phím máy tính ban phim may tinh", "computer keyboard", "computer4 computer keyboard ban phim may tinh ban "),
    em!("🖱", "computer5", 3, "chuột máy tính máy tính chuot may tinh may tinh", "computer mouse", "computer5 computer mouse chuot may tinh may tinh c"),
    em!("🖨", "computer6", 3, "máy in máy tính may in may tinh", "computer printer", "computer6 computer printer may in may tinh may in "),
    em!("🖲", "computer7", 3, "bi xoay máy tính bi xoay may tinh", "computer trackball", "computer7 computer trackball bi xoay may tinh bi x"),
    em!("😣", "concentrate", 1, "đau đầu kiên nhẫn mặt mặt kiên nhẫn tập trung dau dau kien nhan mat", "concentrate concentration face", "concentrate concentrate concentration face dau dau"),
    em!("🫙", "condiment", 7, "bình đựng cửa hàng gia vị nước sốt thùng chứa trống rỗng binh dung cua hang gia vi", "condiment container empty", "condiment condiment container empty binh dung cua "),
    em!("🧂", "condiment2", 6, "bình lắc gia vị muối binh lac gia vi muoi", "condiment flavor mad", "condiment2 condiment flavor mad binh lac gia vi mu"),
    em!("🫤", "confused", 7, "buồn chán hoài nghi không chắc chắn mặt có miệng xiên thất vọng buon chan hoai nghi khong chac chan", "confused confusion diagonal", "confused confused confusion diagonal buon chan hoa"),
    em!("🚩", "construction", 7, "cờ cờ tam giác đánh dấu xây dựng co co tam giac danh dau", "construction flag golf", "construction construction flag golf co co tam giac"),
    em!("🔭", "contact", 3, "dụng cụ khoa học kính viễn vọng dung cu khoa hoc kinh vien vong", "contact extraterrestrial science", "contact contact extraterrestrial science dung cu k"),
    em!("🔎", "contact2", 3, "dụng cụ kính kính lúp nghiêng sang phải kính phóng đại nghiêng sang phải phóng đại tìm kiếm dung cu kinh kinh lup nghieng sang phai", "contact glass lab", "contact2 contact glass lab dung cu kinh kinh lup n"),
    em!("◈", "containing", 7, "hình kim cương rỗng chứa hình kim cương đặc hinh kim cuong rong chua hinh kim cuong dac", "containing diamond filled", "containing containing diamond filled hinh kim cuon"),
    em!("🎛", "control", 5, "điều khiển nhạc núm núm điều khiển dieu khien nhac num", "control knobs music", "control control knobs music dieu khien nhac num nu"),
    em!("🛂", "control2", 7, "hộ chiếu kiểm soát kiểm soát hộ chiếu ho chieu kiem soat kiem soat ho chieu", "control passport", "control2 control passport ho chieu kiem soat kiem "),
    em!("🎮", "controller", 5, "giải trí tay điều khiển thiết bị điều khiển trò chơi trò chơi điện tử giai tri tay dieu khien thiet bi dieu khien", "controller entertainment game", "controller controller entertainment game giai tri "),
    em!("🥨", "convoluted", 6, "bánh quy xoắn xoắn banh quy xoan xoan", "convoluted pretzel twisted", "convoluted convoluted pretzel twisted banh quy xoa"),
    em!("🍚", "cooked", 5, "cơm gạo nấu chín com gao nau chin", "cooked food rice", "cooked cooked food rice com gao nau chin com gao n"),
    em!("🥠", "cookie", 6, "bánh quy may mắn tiên tri banh quy may man tien tri", "cookie fortune prophecy", "cookie cookie fortune prophecy banh quy may man ti"),
    em!("🍽", "cooking", 5, "dao đĩa dĩa và dao với đĩa nấu nướng nĩa dao dia dia va dao voi dia", "cooking dinner eat", "cooking cooking dinner eat dao dia dia va dao voi "),
    em!("🚁", "copter", 7, "máy bay trực thăng xe cộ may bay truc thang xe co", "copter helicopter roflcopter", "copter copter helicopter roflcopter may bay truc t"),
    em!("🪢", "cord", 7, "bện buộc dây thừng nút thắt rối xoắn ben buoc day thung", "cord knot rope", "cord cord knot rope ben buoc day thung nut that ro"),
    em!("🌽", "corn", 4, "bắp ngô bap ngo", "corn crops ear", "corn corn crops ear bap ngo bap ngo"),
    em!("🍿", "corn2", 5, "bỏng ngô phim bong ngo phim", "corn movie pop", "corn2 corn movie pop bong ngo phim bong ngo phim"),
    em!("🪌", "correction", 7, "chà xát hoàn tác loại bỏ lỗi sai sót sửa đổi tẩy vẽ viết xoá cha xat hoan tac loai bo", "correction delete drawing", "correction correction delete drawing cha xat hoan "),
    em!("💄", "cosmetics", 2, "mỹ phẩm son môi trang điểm my pham son moi trang diem", "cosmetics date lipstick", "cosmetics cosmetics date lipstick my pham son moi "),
    em!("😫", "cost", 1, "mặt mặt mệt mỏi mệt mỏi mat mat met moi met moi", "cost face feels", "cost cost face feels mat mat met moi met moi mat m"),
    em!("🛋", "couch", 7, "đèn đi văng ghế dài và đèn khách sạn den di vang ghe dai va den", "couch hotel lamp", "couch couch hotel lamp den di vang ghe dai va den "),
    em!("🤠", "cowboy", 6, "cao bồi mặt mặt đội mũ cao bồi mũ nữ cao bồi cao boi mat mat doi mu cao boi", "cowboy cowgirl face", "cowboy cowboy cowgirl face cao boi mat mat doi mu "),
    em!("🔓", "cracked", 3, "khóa mở khoa mo", "cracked lock open", "cracked cracked lock open khoa mo khoa mo"),
    em!("🍘", "cracker", 5, "bánh quy giòn gạo thực phẩm banh quy gion gao thuc pham", "cracker food rice", "cracker cracker food rice banh quy gion gao thuc p"),
    em!("🖍", "crayon", 3, "bút sáp màu but sap mau", "crayon", "crayon crayon but sap mau but sap mau"),
    em!("🫨", "crazy", 7, "choáng động đất hốt hoảng lắc mặt ngạc nhiên rung sốc sửng sốt wow choang dong dat hot hoang", "crazy daze earthquake", "crazy crazy daze earthquake choang dong dat hot ho"),
    em!("😜", "crazy2", 1, "lưỡi mắt mặt mặt lè lưỡi nháy mắt nháy mắt nói đùa luoi mat mat", "crazy epic eye", "crazy2 crazy epic eye luoi mat mat mat le luoi nha"),
    em!("🤪", "crazy3", 6, "lớn mắt mặt làm trò hề ngốc nhỏ lon mat mat lam tro he", "crazy eye eyes", "crazy3 crazy eye eyes lon mat mat lam tro he ngoc "),
    em!("🍦", "cream", 5, "cái kem kem mềm món tráng miệng ngọt cai kem kem mem", "cream dessert food", "cream cream dessert food cai kem kem mem mon trang"),
    em!("🍨", "cream2", 5, "kem món tráng miệng ngọt kem mon trang mieng ngot", "cream dessert food", "cream2 cream dessert food kem mon trang mieng ngot"),
    em!("👹", "creature", 2, "mặt mặt quỷ quái vật quỷ ăn thịt người sinh vật truyện cổ tích tưởng tượng mat mat quy quai vat", "creature devil face", "creature creature devil face mat mat quy quai vat "),
    em!("🧜", "creature2", 6, "chàng tiên cá công chúa cá đinh ba nàng tiên cá người cá sinh vật biển thần thoại truyện cổ tích chang tien ca cong chua ca dinh ba", "creature fairytale folklore", "creature2 creature fairytale folklore chang tien c"),
    em!("🌒", "crescent", 4, "lưỡi liềm mặt trăng trăng lưỡi liềm đầu tháng tròn dần luoi liem mat trang trang luoi liem dau thang", "crescent dreams moon", "crescent crescent dreams moon luoi liem mat trang "),
    em!("☪", "crescent2", 1, "hồi giáo người theo đạo hồi sao và trăng lưỡi liềm tôn giáo hoi giao nguoi theo dao hoi sao va trang luoi liem", "crescent islam muslim", "crescent2 crescent islam muslim hoi giao nguoi the"),
    em!("🌙", "crescent3", 4, "lưỡi liềm mặt trăng trăng lưỡi liềm luoi liem mat trang trang luoi liem", "crescent moon ramadan", "crescent3 crescent moon ramadan luoi liem mat tran"),
    em!("🌘", "crescent4", 4, "cuối tháng không gian lưỡi liềm mặt trăng trăng lưỡi liềm cuối tháng cuoi thang khong gian luoi liem", "crescent moon space", "crescent4 crescent moon space cuoi thang khong gia"),
    em!("🤞", "cross", 6, "bàn tay chéo hai ngón tay bắt chéo may mắn ngón tay ban tay cheo hai ngon tay bat cheo", "cross crossed finger", "cross cross crossed finger ban tay cheo hai ngon t"),
    em!("🧘", "cross2", 6, "an lạc bắt chéo chân người ngồi kiết già người ở tư thế hoa sen thanh bình thiền thư giãn yoga yogi an lac bat cheo chan nguoi ngoi kiet gia", "cross legged legs", "cross2 cross legged legs an lac bat cheo chan nguo"),
    em!("⚔", "crossed", 1, "bắt chéo kiếm kiếm bắt chéo vũ khí bat cheo kiem kiem bat cheo", "crossed swords weapon", "crossed crossed swords weapon bat cheo kiem kiem b"),
    em!("😵", "crossedout", 1, "chóng mặt mặt mặt chóng mặt mệt ốm chong mat mat mat chong mat", "crossed-out dead dizzy", "crossedout crossed-out dead dizzy chong mat mat ma"),
    em!("🤴", "crown", 6, "cổ tích giả tưởng hoàng gia hoàng tử vua vương miện co tich gia tuong hoang gia", "crown fairy fairytale", "crown crown fairy fairytale co tich gia tuong hoan"),
    em!("👸", "crown2", 2, "cổ tích công chúa giả tưởng hoàng gia hoàng hậu vương miện co tich cong chua gia tuong", "crown fairy fairytale", "crown2 crown fairy fairytale co tich cong chua gia"),
    em!("🫅", "crown3", 7, "cao quý hoàng gia người đội vương miện quân vương vương giả cao quy hoang gia nguoi doi vuong mien", "crown monarch noble", "crown3 crown monarch noble cao quy hoang gia nguoi"),
    em!("😢", "cry", 1, "buồn khóc mặt nước mắt buon khoc mat", "awful cry crying", "cry awful cry crying buon khoc mat nuoc mat buon k"),
    em!("😩", "crying", 1, "kiệt sức mặt mặt kiệt sức mệt mỏi kiet suc mat mat kiet suc", "crying face fail", "crying crying face fail kiet suc mat mat kiet suc "),
    em!("🤣", "crying2", 6, "cười cười chảy nước mắt cười sung sướng lăn mặt mặt cười lăn cười bò sàn cuoi cuoi chay nuoc mat cuoi sung suong", "crying face floor", "crying2 crying face floor cuoi cuoi chay nuoc mat "),
    em!("😪", "crying3", 1, "buồn buồn ngủ khóc mặt mặt buồn ngủ buon buon ngu khoc", "crying face good", "crying3 crying face good buon buon ngu khoc mat ma"),
    em!("🥒", "cucumber", 6, "dưa chua dưa chuột thức ăn thực vật dua chua dua chuot thuc an", "cucumber food pickle", "cucumber cucumber food pickle dua chua dua chuot t"),
    em!("🥤", "cup", 6, "cốc mạch nha nước nước ép ống hút soda uống coc mach nha nuoc", "cup drink juice", "cup cup drink juice coc mach nha nuoc nuoc ep ong "),
    em!("🪠", "cup2", 7, "dụng cụ thông tắc hút lực cốc nhà vệ sinh thợ sửa ống nước dung cu thong tac hut luc coc", "cup force plumber", "cup2 cup force plumber dung cu thong tac hut luc c"),
    em!("🪉", "cupid", 7, "âm nhạc dàn nhạc nhạc cụ thần tình yêu tình yêu am nhac dan nhac nhac cu", "cupid harp instrument", "cupid cupid harp instrument am nhac dan nhac nhac "),
    em!("🤲", "cupped", 6, "cầu nguyện hai bàn tay chạm vào nhau lời cầu nguyện cau nguyen hai ban tay cham vao nhau loi cau nguyen", "cupped dua hands", "cupped cupped dua hands cau nguyen hai ban tay cha"),
    em!("➿", "curl", 7, "cong kép vòng lặp vòng lặp đôi vòng lặp kép cong kep vong lap", "curl curly double", "curl curl curly double cong kep vong lap vong lap "),
    em!("➰", "curl2", 7, "cong vòng lặp cong vong lap", "curl curly loop", "curl2 curl curly loop cong vong lap cong vong lap"),
    em!("📃", "curl3", 2, "quăn tài liệu trang trang bị quăn quan tai lieu trang", "curl document page", "curl3 curl document page quan tai lieu trang trang"),
    em!("🥌", "curling", 6, "bi đá trên băng đá trò chơi bi da tren bang da tro choi", "curling game rock", "curling curling game rock bi da tren bang da tro c"),
    em!("🍛", "curry", 5, "cà ri cơm cơm cà ri ca ri com com ca ri", "curry food rice", "curry curry food rice ca ri com com ca ri ca ri co"),
    em!("🍮", "custard", 5, "bánh bánh trứng món tráng miệng ngọt banh banh trung mon trang mieng", "custard dessert pudding", "custard custard dessert pudding banh banh trung mo"),
    em!("🛃", "customs", 7, "hải quan hai quan", "customs packing", "customs customs packing hai quan hai quan"),
    em!("✂", "cut", 7, "cắt dụng cụ kéo cat dung cu keo", "cut cutting paper", "cut cut cutting paper cat dung cu keo cat dung cu "),
    em!("🌀", "cyclone", 4, "bão choáng váng hình lốc xoáy xoáy bao choang vang hinh loc xoay", "cyclone dizzy hurricane", "cyclone cyclone dizzy hurricane bao choang vang hi"),
    em!("🗡", "dagger", 3, "dao dao găm nguy hiểm vũ khí dao dao gam nguy hiem", "dagger knife weapon", "dagger dagger knife weapon dao dao gam nguy hiem v"),
    em!("🕺", "dance", 3, "khiêu vũ người đàn ông người đàn ông đang khiêu vũ khieu vu nguoi dan ong nguoi dan ong dang khieu vu", "dance dancer dancing", "dance dance dancer dancing khieu vu nguoi dan ong "),
    em!("💃", "dance2", 2, "khiêu vũ người phụ nữ đang khiêu vũ nhảy phụ nữ khieu vu nguoi phu nu dang khieu vu nhay", "dance dancer dancing", "dance2 dance dancer dancing khieu vu nguoi phu nu "),
    em!("⚡", "danger", 1, "cú đánh điện điện cao thế nguy hiểm sét tự nhiên cu danh dien dien cao the", "danger electric electricity", "danger danger electric electricity cu danh dien di"),
    em!("🍡", "dango", 5, "bánh trôi nhật bản món kiểu nhật bản món tráng miệng ngọt que banh troi nhat ban mon kieu nhat ban mon trang mieng", "dango dessert japanese", "dango dango dessert japanese banh troi nhat ban mo"),
    em!("🏿", "dark", 5, "loại 6 màu da màu da tối loai 6 mau da mau da toi", "6 dark skin", "dark 6 dark skin loai 6 mau da mau da toi loai 6 m"),
    em!("🕶", "dark2", 3, "bóng tối đeo kính kính mắt kính râm mắt bong toi deo kinh kinh mat", "dark eye eyewear", "dark2 dark eye eyewear bong toi deo kinh kinh mat "),
    em!("🌑", "dark3", 4, "bóng tối mặt trăng trăng non bong toi mat trang trang non", "dark moon new", "dark3 dark moon new bong toi mat trang trang non b"),
    em!("〰", "dash", 7, "dấu dấu gạch ngang dấu gạch ngang lượn sóng lượn sóng dau dau gach ngang dau gach ngang luon song", "dash punctuation wavy", "dash dash punctuation wavy dau dau gach ngang dau "),
    em!("😗", "date", 1, "hôn mặt hon mat", "143 date dating", "date 143 date dating hon mat hon mat"),
    em!("💋", "dating", 2, "dấu nụ hôn hôn môi dau nu hon hon moi", "dating emotion heart", "dating dating emotion heart dau nu hon hon moi dau"),
    em!("✡", "david", 7, "david do thái ngôi sao ngôi sao sáu cánh người do thái tôn giáo david do thai ngoi sao", "david jew jewish", "david david jew jewish david do thai ngoi sao ngoi"),
    em!("🧖", "day", 6, "mát xa người ở trong phòng xông hơi người phụ nữ trong phòng xông hơi nhà tắm hơi phòng xông hơi sang chảnh spa thư giãn mat xa nguoi o trong phong xong hoi nguoi phu nu trong phong xong hoi", "day luxurious pamper", "day day luxurious pamper mat xa nguoi o trong phon"),
    em!("🌳", "deciduous", 4, "cây cây rụng lá rơi rụng lá cay cay rung la roi", "deciduous forest green", "deciduous deciduous forest green cay cay rung la r"),
    em!("🪴", "decor", 7, "chậu cây mọc nhà nuôi dưỡng thực vật trang trí trồng trong chậu chau cay moc nha", "decor grow house", "decor decor grow house chau cay moc nha nuoi duong"),
    em!("💟", "decoration", 2, "hình trang trí trái tim trái tim hinh trang tri trai tim trai tim", "143 decoration emotion", "decoration 143 decoration emotion hinh trang tri t"),
    em!("🪯", "deg", 7, "biểu tượng khanda deg tegh fateh đức tin khalsa sikh sikh giáo tôn giáo bieu tuong khanda deg tegh fateh duc tin", "deg fateh khalsa", "deg deg fateh khalsa bieu tuong khanda deg tegh fa"),
    em!("😋", "delicious", 1, "cười mặt mặt thưởng thức món ngon ngon ngon tuyệt thưởng thức cuoi mat mat thuong thuc mon ngon", "delicious eat face", "delicious delicious eat face cuoi mat mat thuong t"),
    em!("📨", "delivering", 2, "email nhận phong bì phong bì thư đến thư thư đến email nhan phong bi", "delivering e-mail email", "delivering delivering e-mail email email nhan phon"),
    em!("😈", "demon", 1, "cười mặt mặt cười có sừng sừng truyện cổ tích tưởng tượng cuoi mat mat cuoi co sung", "demon devil evil", "demon demon devil evil cuoi mat mat cuoi co sung s"),
    em!("🦷", "dentist", 6, "nha sĩ răng trắng trắng ngọc nha si rang trang", "dentist pearly teeth", "dentist dentist pearly teeth nha si rang trang tra"),
    em!("🫥", "depressed", 7, "ẩn biến mất chán nản hướng nội mặt có đường viền chấm chấm thất vọng vô hình an bien mat chan nan", "depressed disappear dotted", "depressed depressed disappear dotted an bien mat c"),
    em!("🏚", "derelict", 5, "bỏ hoang ngôi nhà ngôi nhà bỏ hoang bo hoang ngoi nha ngoi nha bo hoang", "derelict home house", "derelict derelict home house bo hoang ngoi nha ngo"),
    em!("🏜", "desert", 5, "sa mạc sa mac", "desert", "desert desert sa mac sa mac"),
    em!("🏝", "desert2", 5, "đảo hoang dao hoang", "desert island", "desert2 desert island dao hoang dao hoang"),
    em!("🍧", "dessert", 5, "bào đá bào kem món tráng miệng ngọt bao da bao kem", "dessert ice restaurant", "dessert dessert ice restaurant bao da bao kem mon "),
    em!("🕵", "detective", 3, "gián điệp thám tử trinh thám gian diep tham tu trinh tham", "detective sleuth spy", "detective detective sleuth spy gian diep tham tu t"),
    em!("💍", "diamond", 2, "kim cương nhẫn kim cuong nhan", "diamond engaged engagement", "diamond diamond engaged engagement kim cuong nhan "),
    em!("💎", "diamond2", 2, "đá quý đồ nữ trang kim cương viên ngọc da quy do nu trang kim cuong", "diamond engagement gem", "diamond2 diamond engagement gem da quy do nu trang"),
    em!("◆", "diamond3", 7, "hình kim cương đặc hinh kim cuong dac", "diamond filled", "diamond3 diamond filled hinh kim cuong dac hinh ki"),
    em!("🔶", "diamond4", 3, "hình học hình thoi hình thoi lớn màu cam màu cam hinh hoc hinh thoi hinh thoi lon mau cam", "diamond geometric large", "diamond4 diamond geometric large hinh hoc hinh tho"),
    em!("🔸", "diamond5", 3, "hình học hình thoi hình thoi nhỏ màu cam màu cam hinh hoc hinh thoi hinh thoi nho mau cam", "diamond geometric orange", "diamond5 diamond geometric orange hinh hoc hinh th"),
    em!("◇", "diamond6", 7, "hình kim cương rỗng hinh kim cuong rong", "diamond hollow", "diamond6 diamond hollow hinh kim cuong rong hinh k"),
    em!("◊", "diamond7", 7, "hình quả trám hình thoi kim cương hinh qua tram hinh thoi kim cuong", "diamond lozenge rhombus", "diamond7 diamond lozenge rhombus hinh qua tram hin"),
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
    em!("🦪", "diving2", 6, "hàu lặn ngọc trai hau lan ngoc trai", "diving oyster pearl", "diving2 diving oyster pearl hau lan ngoc trai hau "),
    em!("🪔", "diya", 7, "dầu đèn diya dau den diya", "diya lamp light", "diya diya lamp light dau den diya dau den diya"),
    em!("🥴", "dizzy", 6, "chếnh choáng chóng mặt mặt choáng váng mắt đảo điên miệng uốn lượn say xỉn chenh choang chong mat mat choang vang", "dizzy drunk eyes", "dizzy dizzy drunk eyes chenh choang chong mat mat "),
    em!("🧞", "djinn", 6, "chà đèn thần đèn thần điều ước huyền bí kỳ ảo ma thần thần thần đèn cha den than den than dieu uoc", "djinn fantasy genie", "djinn djinn fantasy genie cha den than den than di"),
    em!("⛔", "do", 1, "cấm cấm vào giao thông không cho phép lối vào cam cam vao giao thong", "do entry fail", "do do entry fail cam cam vao giao thong khong cho "),
    em!("💊", "doctor", 2, "bác sĩ bệnh thuốc viên thuốc vitamin bac si benh thuoc", "doctor drugs medicated", "doctor doctor drugs medicated bac si benh thuoc vi"),
    em!("💉", "doctor2", 2, "bệnh kim ống tiêm thuốc tiêm vắc-xin benh kim ong tiem", "doctor flu medicine", "doctor2 doctor flu medicine benh kim ong tiem thuo"),
    em!("🩺", "doctor3", 7, "bác sĩ ống nghe tim y tế bac si ong nghe tim", "doctor heart medicine", "doctor3 doctor heart medicine bac si ong nghe tim "),
    em!("📄", "document", 2, "tài liệu trang trang hướng lên trên tai lieu trang trang huong len tren", "document facing page", "document document facing page tai lieu trang trang"),
    em!("🌭", "dog", 4, "bánh mì xúc xích xúc xích banh mi xuc xich xuc xich", "dog frankfurter hot", "dog dog frankfurter hot banh mi xuc xich xuc xich "),
    em!("⏳", "done", 7, "bộ định thời cát đồng hồ cát đồng hồ cát đang chảy bo dinh thoi cat dong ho cat", "done flowing hourglass", "done done flowing hourglass bo dinh thoi cat dong "),
    em!("⌛", "done2", 7, "bộ định thời cát đồng hồ cát đồng hồ cát đã chảy hết đồng hồ hẹn giờ bo dinh thoi cat dong ho cat", "done hourglass sand", "done2 done hourglass sand bo dinh thoi cat dong ho"),
    em!("🔯", "dotted", 3, "may mắn ngôi sao ngôi sao sáu cánh có dấu chấm may man ngoi sao ngoi sao sau canh co dau cham", "dotted fortune jewish", "dotted dotted fortune jewish may man ngoi sao ngoi"),
    em!("🤷", "doubt", 6, "ai mà biết được có thể hững hờ không biết nghi ngờ người nhún vai nhún vai sao cũng được thờ ơ ai ma biet duoc co the hung ho", "doubt dunno guess", "doubt doubt dunno guess ai ma biet duoc co the hun"),
    em!("🔻", "down", 3, "đỏ hình học tam giác màu đỏ trỏ xuống dưới xuống do hinh hoc tam giac mau do tro xuong duoi", "down geometric pointed", "down down geometric pointed do hinh hoc tam giac m"),
    em!("▾", "downpointing", 7, "hình tam giác nhỏ đặc hướng xuống hinh tam giac nho dac huong xuong", "down-pointing filled small", "downpointing down-pointing filled small hinh tam g"),
    em!("▿", "downpointing2", 7, "hình tam giác nhỏ rỗng hướng xuống hinh tam giac nho rong huong xuong", "down-pointing hollow small", "downpointing2 down-pointing hollow small hinh tam "),
    em!("▽", "downpointing3", 7, "hình tam giác rỗng hướng xuống hinh tam giac rong huong xuong", "down-pointing hollow triangle", "downpointing3 down-pointing hollow triangle hinh t"),
    em!("🀄", "dragon", 7, "đỏ mạt chược mạt chược rồng đỏ trò chơi do mat chuoc mat chuoc rong do", "dragon game mahjong", "dragon dragon game mahjong do mat chuoc mat chuoc "),
    em!("🌜", "dreams", 4, "mặt mặt trăng phần tư trăng hạ huyền hình mặt người mat mat trang phan tu", "dreams face last", "dreams dreams face last mat mat trang phan tu tran"),
    em!("🥛", "drink", 6, "cốc đồ uống sữa coc do uong sua", "drink glass milk", "drink drink glass milk coc do uong sua coc do uong"),
    em!("🧉", "drink2", 6, "đồ uống trà nhựa ruồi do uong tra nhua ruoi", "drink mate", "drink2 drink mate do uong tra nhua ruoi do uong tr"),
    em!("🚰", "drinking", 7, "nước uống uống được nuoc uong uong duoc", "drinking potable water", "drinking drinking potable water nuoc uong uong duo"),
    em!("🫟", "drip", 7, "bắn tung tóe ngày lễ sơn tràn vết ố ban tung toe ngay le son", "drip holi ink", "drip drip holi ink ban tung toe ngay le son tran v"),
    em!("🤤", "drooling", 6, "chảy dãi mặt mặt chảy dãi chay dai mat mat chay dai", "drooling face", "drooling drooling face chay dai mat mat chay dai c"),
    em!("🚦", "drove", 7, "biển báo đèn đèn giao thông dọc giao thông bien bao den den giao thong doc", "drove intersection light", "drove drove intersection light bien bao den den gi"),
    em!("🥁", "drum", 6, "dùi trống nhạc trống dui trong nhac trong", "drum drumsticks music", "drum drum drumsticks music dui trong nhac trong du"),
    em!("🛢", "drum2", 7, "dầu thùng dau thung", "drum oil", "drum2 drum oil dau thung dau thung"),
    em!("🚱", "dry", 7, "không dùng để uống không uống được nước nước không uống được khong dung de uong khong uong duoc nuoc", "dry non-drinking non-potable", "dry dry non-drinking non-potable khong dung de uon"),
    em!("🥟", "dumpling", 6, "bánh bao sủi cảo banh bao sui cao", "dumpling empanada gyōza", "dumpling dumpling empanada gyōza banh bao sui cao"),
    em!("🥵", "dying", 6, "đỏ mặt đổ mồ hôi mặt nóng nóng sốc nhiệt sốt do mat do mo hoi mat nong", "dying face feverish", "dying dying face feverish do mat do mo hoi mat non"),
    em!("🥀", "dying2", 6, "héo hoa heo hoa", "dying flower wilted", "dying2 dying flower wilted heo hoa heo hoa"),
    em!("🧨", "dynamite", 6, "nổ pháo pháo hoa thuốc nổ no phao phao hoa", "dynamite explosive fire", "dynamite dynamite explosive fire no phao phao hoa "),
    em!("🌾", "ear", 4, "bó lúa bông lúa gạo thực vật bo lua bong lua gao", "ear grain grains", "ear ear grain grains bo lua bong lua gao thuc vat "),
    em!("🎧", "earbud", 5, "âm thanh tai nghe am thanh tai nghe", "earbud headphone sound", "earbud earbud headphone sound am thanh tai nghe am"),
    em!("🌐", "earth", 4, "địa cầu internet kinh tuyến thế giới trái đất ttoàn thế giới web dia cau internet kinh tuyen", "earth globe internet", "earth earth globe internet dia cau internet kinh t"),
    em!("🥄", "eat", 6, "bộ đồ ăn thìa bo do an thia", "eat spoon tableware", "eat eat spoon tableware bo do an thia bo do an thi"),
    em!("♪", "eighth", 1, "âm nhạc móc đơn nốt nốt móc đơn phần tám am nhac moc don not", "eighth music note", "eighth eighth music note am nhac moc don not not m"),
    em!("✴", "eightpointed", 7, "ngôi sao ngôi sao tám cánh ngoi sao ngoi sao tam canh", "* eight-pointed star", "eightpointed * eight-pointed star ngoi sao ngoi sa"),
    em!("🔌", "electric", 3, "điện phích cắm điện dien phich cam dien", "electric electricity plug", "electric electric electricity plug dien phich cam "),
    em!("🔦", "electric2", 3, "ánh sáng đèn pin điện dụng cụ anh sang den pin dien", "electric flashlight light", "electric2 electric flashlight light anh sang den p"),
    em!("🧝", "elf", 6, "cổ tích kỳ ảo phép thuật thần bí tộc tiên yêu ma yêu tinh co tich ky ao phep thuat", "elf elves enchantment", "elf elf elves enchantment co tich ky ao phep thuat"),
    em!("✉", "email", 7, "email phong bì thư email phong bi thu", "e-mail email envelope", "email e-mail email envelope email phong bi thu ema"),
    em!("📧", "email2", 2, "email thư email thu", "e-mail email letter", "email2 e-mail email letter email thu email thu"),
    em!("🙈", "embarrassed", 1, "cấm điều xấu khỉ khỉ không nhìn điều xấu mặt nhìn cam dieu xau khi", "embarrassed evil face", "embarrassed embarrassed evil face cam dieu xau khi"),
    em!("🪡", "embroidery", 7, "chỉ khâu khâu kim may may đo thêu chi khau khau kim", "embroidery needle sew", "embroidery embroidery needle sew chi khau khau kim"),
    em!("🦺", "emergency", 6, "an toàn áo áo bảo hộ cứu hộ khẩn cấp an toan ao ao bao ho", "emergency safety vest", "emergency emergency safety vest an toan ao ao bao "),
    em!("💖", "emotion", 2, "bị kích thích lấp lánh trái tim lấp lánh bi kich thich lap lanh trai tim lap lanh", "143 emotion excited", "emotion 143 emotion excited bi kich thich lap lanh"),
    em!("💗", "emotion2", 2, "bị kích thích lo lắng nhịp tim phát triển trái tim lớn dần bi kich thich lo lang nhip tim", "143 emotion excited", "emotion2 143 emotion excited bi kich thich lo lang"),
    em!("🩶", "emotion3", 7, "143 bạc cảm xúc đặc biệt trái tim trái tim màu xám xám xám đen yêu 143 bac cam xuc", "143 emotion gray", "emotion3 143 emotion gray 143 bac cam xuc dac biet"),
    em!("💚", "emotion4", 2, "màu lục trái tim màu lục mau luc trai tim mau luc", "143 emotion green", "emotion4 143 emotion green mau luc trai tim mau lu"),
    em!("❤", "emotion5", 7, "cảm xúc tình yêu trái tim trái tim màu đỏ cam xuc tinh yeu trai tim", "emotion heart love", "emotion5 emotion heart love cam xuc tinh yeu trai "),
    em!("🚒", "engine", 7, "động cơ lửa xe cứu hỏa xe tải dong co lua xe cuu hoa", "engine fire truck", "engine engine fire truck dong co lua xe cuu hoa xe"),
    em!("🎣", "entertainment", 5, "cá cần câu cần câu cá giải trí thể thao ca can cau can cau ca", "entertainment fish fishing", "entertainment entertainment fish fishing ca can ca"),
    em!("📻", "entertainment2", 2, "radio video radio video", "entertainment radio tbt", "entertainment2 entertainment radio tbt radio video"),
    em!("🚫", "entry", 7, "bị cấm cấm không không có lối vào bi cam cam khong", "entry forbidden no", "entry entry forbidden no bi cam cam khong khong co"),
    em!("🧧", "envelope", 6, "bao lì xì chúc may mắn hồng bao lì xì quà tặng tiền bao li xi chuc may man hong bao", "envelope gift good", "envelope envelope gift good bao li xi chuc may man"),
    em!("😱", "epic", 1, "kinh sợ la hét mặt mặt la hét kinh hãi sợ sợ hãi kinh so la het mat", "epic face fear", "epic epic face fear kinh so la het mat mat la het "),
    em!("😯", "epic2", 1, "choáng váng làm thinh mặt mặt làm thinh ngạc nhiên choang vang lam thinh mat", "epic face hushed", "epic2 epic face hushed choang vang lam thinh mat m"),
    em!("🌋", "eruption", 4, "núi núi lửa phun trào thiên nhiên nui nui lua phun trao", "eruption mountain nature", "eruption eruption mountain nature nui nui lua phun"),
    em!("🤩", "excited", 6, "cười toét mắt mặt ngôi sao ngưỡng mộ cuoi toet mat mat", "excited eyes face", "excited excited eyes face cuoi toet mat mat ngoi s"),
    em!("⁉", "exclamation", 7, "chấm câu chấm hỏi chấm than dấu dấu chấm than và dấu chấm hỏi cham cau cham hoi cham than", "! !? ?", "exclamation ! !? ? cham cau cham hoi cham than dau"),
    em!("🙆", "exercise", 1, "cử chỉ đồng ý người ra hiệu đồng ý ok tay thể dục cu chi dong y nguoi ra hieu dong y", "exercise gesture gesturing", "exercise exercise gesture gesturing cu chi dong y "),
    em!("🔬", "experiment", 3, "dụng cụ khoa học kính hiển vi kính hiển vị thí nghiệm dung cu khoa hoc kinh hien vi", "experiment lab microscope", "experiment experiment lab microscope dung cu khoa "),
    em!("🧯", "extinguish", 6, "bình chữa cháy chữa cháy cứu hỏa dập dập tắt lửa binh chua chay chua chay cuu hoa", "extinguish extinguisher fire", "extinguish extinguish extinguisher fire binh chua "),
    em!("🙄", "eyeroll", 1, "cái gì vậy đu đưa không quan tâm mắt mặt mặt có mắt đu đưa sao cũng được cai gi vay du dua khong quan tam", "eyeroll eyes face", "eyeroll eyeroll eyes face cai gi vay du dua khong "),
    em!("🤧", "face", 6, "cúm hắt hơi mặt mặt hắt hơi sức khỏe cum hat hoi mat", "face fever flu", "face face fever flu cum hat hoi mat mat hat hoi su"),
    em!("🤢", "face10", 6, "buồn nôn mặt mặt buồn nôn nôn mửa buon non mat mat buon non", "face gross nasty", "face10 face gross nasty buon non mat mat buon non "),
    em!("🤗", "face11", 6, "mặt ôm mat om", "face hands hug", "face11 face hands hug mat om mat om"),
    em!("☺", "face12", 1, "cười mặt thoải mái thư giãn cuoi mat thoai mai", "face happy outlined", "face12 face happy outlined cuoi mat thoai mai thu "),
    em!("🙂", "face13", 1, "cười mặt mặt cười mỉm cuoi mat mat cuoi mim", "face happy slightly", "face13 face happy slightly cuoi mat mat cuoi mim c"),
    em!("🗣", "face14", 3, "cái đầu đang nói đầu người đang nói hình bóng khuôn mặt nói cai dau dang noi dau nguoi dang noi", "face head silhouette", "face14 face head silhouette cai dau dang noi dau n"),
    em!("🙃", "face15", 1, "lộn ngược mặt mặt lộn ngược lon nguoc mat mat lon nguoc", "face hehe smile", "face15 face hehe smile lon nguoc mat mat lon nguoc"),
    em!("🤒", "face16", 6, "mặt mặt có miệng ngậm nhiệt kế mệt nhiệt kế ốm mat mat co mieng ngam nhiet ke met", "face ill sick", "face16 face ill sick mat mat co mieng ngam nhiet k"),
    em!("🤐", "face17", 6, "khóa kéo mặt mặt có miệng bị kéo khóa miệng khoa keo mat mat co mieng bi keo khoa", "face keep mouth", "face17 face keep mouth khoa keo mat mat co mieng b"),
    em!("🤥", "face18", 6, "mặt mặt nói dối nói dối pinocchio mat mat noi doi noi doi", "face liar lie", "face18 face liar lie mat mat noi doi noi doi pinoc"),
    em!("🗿", "face19", 3, "bức tượng khuôn mặt tượng moai tượng moyai buc tuong khuon mat tuong moai", "face moai moyai", "face19 face moai moyai buc tuong khuon mat tuong m"),
    em!("🌛", "face2", 4, "mặt phần tư trăng trăng thượng huyền hình mặt người mat phan tu trang", "face first moon", "face2 face first moon mat phan tu trang trang thuo"),
    em!("🤑", "face20", 6, "mặt mặt có tiền ở miệng miệng tiền mat mat co tien o mieng mieng", "face money money-mouth", "face20 face money money-mouth mat mat co tien o mi"),
    em!("🤖", "face21", 6, "mặt quỷ rô-bốt mat quy ro-bot", "face monster robot", "face21 face monster robot mat quy ro-bot mat quy r"),
    em!("🌚", "face22", 4, "mặt mặt trăng mặt trăng non mat mat trang mat trang non", "face moon new", "face22 face moon new mat mat trang mat trang non m"),
    em!("🤫", "face23", 6, "im lặng mặt ra dấu suỵt suỵt im lang mat ra dau suyt suyt", "face quiet shh", "face23 face quiet shh im lang mat ra dau suyt suyt"),
    em!("🦄", "face24", 6, "kỳ lân mặt mặt kỳ lân ky lan mat mat ky lan", "face unicorn", "face24 face unicorn ky lan mat mat ky lan ky lan m"),
    em!("😉", "face3", 1, "mặt mặt nháy mắt nháy mắt mat mat nhay mat nhay mat", "face flirt heartbreaker", "face3 face flirt heartbreaker mat mat nhay mat nha"),
    em!("☹", "face4", 1, "cau mày mặt mặt buồn mặt cau mày cau may mat mat buon", "face frown frowning", "face4 face frown frowning cau may mat mat buon mat"),
    em!("🙁", "face5", 1, "cau mày mặt mặt hơi cau mày cau may mat mat hoi cau may", "face frown frowning", "face5 face frown frowning cau may mat mat hoi cau "),
    em!("💆", "face6", 2, "đau đầu mặt mát xa người được xoa bóp mặt thẩm mĩ viện thư giãn trị liệu xoa bóp dau dau mat mat xa", "face getting headache", "face6 face getting headache dau dau mat mat xa ngu"),
    em!("🤭", "face7", 6, "mặt với tay che miệng tay che miệng cười xin lỗi mat voi tay che mieng tay che mieng cuoi xin loi", "face giggle giggling", "face7 face giggle giggling mat voi tay che mieng t"),
    em!("🥲", "face8", 6, "biết ơn mặt cười với nước mắt mỉm cười nhẹ nhõm nước mắt tự hào xúc động biet on mat cuoi voi nuoc mat mim cuoi", "face glad grateful", "face8 face glad grateful biet on mat cuoi voi nuoc"),
    em!("🫡", "face9", 7, "chào mặt chào nắng nhà binh ok quân đội vâng chao mat chao nang", "face good luck", "face9 face good luck chao mat chao nang nha binh o"),
    em!("🧚", "fairy", 6, "cánh tiên kỳ ảo oberon puck thần thoại thần tiên tiên titania canh tien ky ao oberon", "fairy fairytale fantasy", "fairy fairy fairytale fantasy canh tien ky ao ober"),
    em!("🧌", "fairy2", 6, "giả tưởng người khổng lồ độc ác quái vật truyện cổ tích gia tuong nguoi khong lo doc ac quai vat", "fairy fantasy monster", "fairy2 fairy fantasy monster gia tuong nguoi khong"),
    em!("🥙", "falafel", 6, "bánh mỳ dẹt bánh mỳ gyro bánh mỳ kẹp thịt đồ ăn falafel nhồi banh my det banh my gyro banh my kep thit", "falafel flatbread food", "falafel falafel flatbread food banh my det banh my"),
    em!("🍁", "falling", 5, "lá cây lá phong rụng la cay la phong rung", "falling leaf maple", "falling falling leaf maple la cay la phong rung la"),
    em!("🌠", "falling2", 4, "ngôi sao phóng rơi sao băng ngoi sao phong roi", "falling night shooting", "falling2 falling night shooting ngoi sao phong roi"),
    em!("🧙", "fantasy", 6, "bà cốt đạo sĩ đồng cốt kỳ ảo pháp sư phép thuật phù thủy thần chú thầy phù thuỷ triệu hồi ba cot dao si dong cot", "fantasy mage magic", "fantasy fantasy mage magic ba cot dao si dong cot "),
    em!("🍟", "fast", 5, "đồ ăn đồ ăn nhanh khoai tây chiên kiểu pháp do an do an nhanh khoai tay chien", "fast food french", "fast fast food french do an do an nhanh khoai tay "),
    em!("🏃", "fast2", 5, "chạy bộ chạy đua maratông chạy nhanh đang đến người chạy tốc độ vội vã chay bo chay dua maratong chay nhanh", "fast hurry marathon", "fast2 fast hurry marathon chay bo chay dua maraton"),
    em!("🐾", "feet", 7, "bàn chân chân dấu dấu chân móng vuốt ban chan chan dau", "feet paw paws", "feet feet paw paws ban chan chan dau dau chan mong"),
    em!("♀", "female", 1, "ký hiệu nữ phụ nữ ky hieu nu phu nu", "female sign woman", "female female sign woman ky hieu nu phu nu ky hieu"),
    em!("🤺", "fencer", 6, "đấu kiếm kiếm người đánh kiếm người đấu kiếm dau kiem kiem nguoi danh kiem", "fencer fencing person", "fencer fencer fencing person dau kiem kiem nguoi d"),
    em!("💁", "fetch", 2, "giúp hất tóc mách nước mỉa mai nghiêm túc người ra hiệu trợ giúp tay thông tin tươi tắn vuốt tóc giup hat toc mach nuoc", "fetch flick flip", "fetch fetch flick flip giup hat toc mach nuoc mia "),
    em!("📁", "file", 2, "tệp thư mục thư mục tệp tep thu muc thu muc tep", "file folder", "file file folder tep thu muc thu muc tep tep thu m"),
    em!("📂", "file2", 2, "mở tệp thư mục thư mục tệp mở mo tep thu muc", "file folder open", "file2 file folder open mo tep thu muc thu muc tep "),
    em!("◣", "filled", 7, "hình tam giác phía dưới bên trái đặc hinh tam giac phia duoi ben trai dac", "filled left lower", "filled filled left lower hinh tam giac phia duoi b"),
    em!("◥", "filled10", 7, "hình tam giác phía trên bên phải đặc hinh tam giac phia tren ben phai dac", "filled right triangle", "filled10 filled right triangle hinh tam giac phia "),
    em!("▸", "filled11", 7, "hình tam giác nhỏ đặc hướng sang phải hinh tam giac nho dac huong sang phai", "filled right-pointing small", "filled11 filled right-pointing small hinh tam giac"),
    em!("▴", "filled12", 7, "hình tam giác nhỏ đặc hướng lên hinh tam giac nho dac huong len", "filled small triangle", "filled12 filled small triangle hinh tam giac nho d"),
    em!("◤", "filled2", 7, "hình tam giác phía trên bên trái đặc hinh tam giac phia tren ben trai dac", "filled left triangle", "filled2 filled left triangle hinh tam giac phia tr"),
    em!("◄", "filled3", 7, "con trỏ đặc hướng sang trái con tro dac huong sang trai", "filled left-pointing pointer", "filled3 filled left-pointing pointer con tro dac h"),
    em!("◂", "filled4", 7, "hình tam giác nhỏ đặc hướng sang trái hinh tam giac nho dac huong sang trai", "filled left-pointing small", "filled4 filled left-pointing small hinh tam giac n"),
    em!("◢", "filled5", 7, "hình tam giác phía dưới bên phải đặc hinh tam giac phia duoi ben phai dac", "filled lower right", "filled5 filled lower right hinh tam giac phia duoi"),
    em!("▰", "filled6", 7, "hình bình hành đặc hinh binh hanh dac", "filled parallelogram", "filled6 filled parallelogram hinh binh hanh dac hi"),
    em!("►", "filled7", 7, "con trỏ đặc hướng sang phải con tro dac huong sang phai", "filled pointer right-pointing", "filled7 filled pointer right-pointing con tro dac "),
    em!("▬", "filled8", 7, "hình chữ nhật đặc hinh chu nhat dac", "filled rectangle", "filled8 filled rectangle hinh chu nhat dac hinh ch"),
    em!("▮", "filled9", 7, "hình chữ nhật dọc đặc hinh chu nhat doc dac", "filled rectangle vertical", "filled9 filled rectangle vertical hinh chu nhat do"),
    em!("🖐", "finger", 3, "dừng ngón tay tay tay xòe ngón giơ lên xòe dung ngon tay tay", "finger fingers hand", "finger finger fingers hand dung ngon tay tay tay x"),
    em!("🖖", "finger2", 3, "ngón tay spock tay tay thần lửa thần lửa ngon tay spock tay", "finger hand hands", "finger2 finger hand hands ngon tay spock tay tay t"),
    em!("🤘", "finger3", 6, "ký hiệu cặp sừng ngón tay sừng tay tuyệt vời ky hieu cap sung ngon tay sung", "finger hand horns", "finger3 finger hand horns ky hieu cap sung ngon ta"),
    em!("☝", "finger4", 1, "chỉ lên ngón tay ngón trỏ ngón trỏ chỉ lên trên tay chi len ngon tay", "finger hand index", "finger4 finger hand index chi len ngon tay ngon tr"),
    em!("🖕", "finger5", 3, "ngón giữa ngón tay tay ngon giua ngon tay tay", "finger hand middle", "finger5 finger hand middle ngon giua ngon tay tay "),
    em!("🤟", "fingers", 6, "anh yêu em ba ngón tay cử chỉ yêu nhau tay anh yeu em ba ngon tay cu chi yeu nhau", "fingers gesture hand", "fingers fingers gesture hand anh yeu em ba ngon ta"),
    em!("🤌", "fingers2", 6, "cái gì cử chỉ tay khum lại kiên nhẫn mỉa mai ngón tay ngón tay khum lại tay thẩm vấn thư giãn cai gi cu chi tay khum lai", "fingers gesture hand", "fingers2 fingers gesture hand cai gi cu chi tay kh"),
    em!("🔥", "fire", 3, "dụng cụ lửa ngọn lửa dung cu lua ngon lua hot", "af burn fire", "fire af burn fire dung cu lua ngon lua dung cu lua"),
    em!("🌓", "first", 4, "mặt trăng phần tư trăng thượng huyền mat trang phan tu trang thuong huyen", "first moon quarter", "first first moon quarter mat trang phan tu trang t"),
    em!("♓", "fish", 1, "con cá cung hoàng đạo lá số tử vi song ngư con ca cung hoang dao la so tu vi", "fish horoscope pisces", "fish fish horoscope pisces con ca cung hoang dao l"),
    em!("🤛", "fist", 6, "hướng trái nắm đấm nắm đấm hướng phía trái huong trai nam dam nam dam huong phia trai", "fist left-facing leftwards", "fist fist left-facing leftwards huong trai nam dam"),
    em!("🤜", "fist2", 6, "hướng phải nắm đấm nắm đấm hướng sang phải huong phai nam dam nam dam huong sang phai", "fist right-facing rightwards", "fist2 fist right-facing rightwards huong phai nam "),
    em!("✋", "five", 7, "bàn tay giơ lên dừng lại tay ban tay gio len dung lai tay", "5 five hand", "five 5 five hand ban tay gio len dung lai tay ban "),
    em!("⛳", "flag", 1, "cờ trong lỗ gôn lỗ thể thao co trong lo gon lo", "flag golf hole", "flag flag golf hole co trong lo gon lo the thao co"),
    em!("📭", "flag2", 2, "hòm thư hộp thư hộp thư được mở với lá cờ nằm ngang mở nằm ngang thư hom thu hop thu hop thu duoc mo voi la co nam ngang", "flag lowered mail", "flag2 flag lowered mail hom thu hop thu hop thu du"),
    em!("📬", "flag3", 2, "hòm thư hộp thư hộp thư được mở với lá cờ đứng mở thư hom thu hop thu hop thu duoc mo voi la co dung", "flag mail mailbox", "flag3 flag mail mailbox hom thu hop thu hop thu du"),
    em!("🏳", "flag4", 5, "cờ trắng vẫy co trang vay", "flag waving white", "flag4 flag waving white co trang vay co trang vay"),
    em!("🪛", "flathead", 7, "bắt vít đầu phẳng dụng cụ tua vít bat vit dau phang dung cu", "flathead handy screw", "flathead flathead handy screw bat vit dau phang du"),
    em!("🧄", "flavoring", 6, "gia vị tỏi gia vi toi", "flavoring garlic", "flavoring flavoring garlic gia vi toi gia vi toi"),
    em!("🧅", "flavoring2", 6, "gia vị hành gia vi hanh", "flavoring onion", "flavoring2 flavoring onion gia vi hanh gia vi hanh"),
    em!("⚜", "fleurdelis", 1, "hiệp sĩ hoa bách hợp hoa diên vĩ hiep si hoa bach hop hoa dien vi", "fleur-de-lis knights", "fleurdelis fleur-de-lis knights hiep si hoa bach h"),
    em!("🌺", "flower", 4, "hoa hoa dâm bụt thực vật hoa hoa dam but thuc vat", "flower hibiscus plant", "flower flower hibiscus plant hoa hoa dam but thuc "),
    em!("🌻", "flower2", 4, "hoa hoa hướng dương mặt trời thực vật hoa hoa huong duong mat troi", "flower outdoors plant", "flower2 flower outdoors plant hoa hoa huong duong "),
    em!("💮", "flower3", 2, "hoa hoa trắng hoa hoa trang", "flower white", "flower3 flower white hoa hoa trang hoa hoa trang"),
    em!("🪀", "fluctuate", 7, "dao động đồ chơi yo-yo dao dong do choi yo-yo", "fluctuate toy yo-yo", "fluctuate fluctuate toy yo-yo dao dong do choi yo-"),
    em!("🪁", "fly", 7, "bay bay lên bay lượn diều bay bay len bay luon", "fly kite soar", "fly fly kite soar bay bay len bay luon dieu bay ba"),
    em!("🌁", "fog", 4, "có sương thời tiết co suong thoi tiet", "fog foggy", "fog fog foggy co suong thoi tiet co suong thoi tie"),
    em!("🥝", "food", 6, "hoa quả kiwi quả kiwi thức ăn hoa qua kiwi qua kiwi", "food fruit kiwi", "food food fruit kiwi hoa qua kiwi qua kiwi thuc an"),
    em!("🍲", "food10", 5, "hầm nồi nồi thức ăn súp ham noi noi thuc an", "food pot soup", "food10 food pot soup ham noi noi thuc an sup ham n"),
    em!("🍠", "food11", 5, "đồ ăn khoai khoai lang nướng ngọt nướng do an khoai khoai lang nuong", "food potato roasted", "food11 food potato roasted do an khoai khoai lang "),
    em!("🥔", "food12", 6, "khoai tây thức ăn thực vật khoai tay thuc an thuc vat", "food potato vegetable", "food12 food potato vegetable khoai tay thuc an thu"),
    em!("🦐", "food13", 6, "nhỏ thức ăn tôm tôm cua nho thuc an tom", "food shellfish shrimp", "food13 food shellfish shrimp nho thuc an tom tom c"),
    em!("🍣", "food14", 5, "sushi thực phẩm sushi thuc pham", "food sushi", "food14 food sushi sushi thuc pham sushi thuc pham"),
    em!("🥭", "food2", 6, "nhiệt đới trái cây xoài nhiet doi trai cay xoai", "food fruit mango", "food2 food fruit mango nhiet doi trai cay xoai nhi"),
    em!("🍅", "food3", 5, "cà chua rau thực vật ca chua rau thuc vat", "food fruit tomato", "food3 food fruit tomato ca chua rau thuc vat ca ch"),
    em!("🥗", "food4", 6, "salad salad rau xanh thức ăn xanh salad salad rau xanh thuc an", "food green salad", "food4 food green salad salad salad rau xanh thuc a"),
    em!("🍢", "food5", 5, "hải sản kẹp món oden que xiên hai san kep mon oden", "food kebab oden", "food5 food kebab oden hai san kep mon oden que xie"),
    em!("🍝", "food6", 5, "nhà hàng pasta spaghetti thịt viên thức ăn nha hang pasta spaghetti", "food meatballs pasta", "food6 food meatballs pasta nha hang pasta spaghett"),
    em!("🫔", "food7", 7, "bánh tamale cuốn mexico pamonha thực phẩm banh tamale cuon mexico", "food mexican pamonha", "food7 food mexican pamonha banh tamale cuon mexico"),
    em!("🥜", "food8", 6, "đậu phộng quả hạch rau củ thức ăn dau phong qua hach rau cu", "food nut peanut", "food8 food nut peanut dau phong qua hach rau cu th"),
    em!("🫒", "food9", 7, "ôliu thức ăn oliu thuc an", "food olive", "food9 food olive oliu thuc an oliu thuc an"),
    em!("🙅", "forbidden", 1, "cấm cử chỉ không bao giờ không cho phép không đời nào người ra hiệu phản đối tay cam cu chi khong bao gio", "forbidden gesture hand", "forbidden forbidden gesture hand cam cu chi khong "),
    em!("🚯", "forbidden2", 7, "bị cấm bị nghiêm cấm cấm xả rác không xả rác bi cam bi nghiem cam cam xa rac", "forbidden litter littering", "forbidden2 forbidden litter littering bi cam bi ng"),
    em!("🚷", "forbidden3", 7, "cấm cấm người đi bộ không không cho phép không có người đi bộ cam cam nguoi di bo khong", "forbidden no not", "forbidden3 forbidden no not cam cam nguoi di bo kh"),
    em!("🚭", "forbidden4", 7, "bị cấm bị nghiêm cấm cấm hút thuốc hút thuốc không bi cam bi nghiem cam cam hut thuoc", "forbidden no not", "forbidden4 forbidden no not bi cam bi nghiem cam c"),
    em!("♾", "forever", 1, "mãi mãi toàn cầu vô cực vô tận mai mai toan cau vo cuc", "forever infinity unbounded", "forever forever infinity unbounded mai mai toan ca"),
    em!("🤵", "formal", 6, "bộ vest chú rể người người mặc bộ vest bo vest chu re nguoi", "formal person tuxedo", "formal formal person tuxedo bo vest chu re nguoi n"),
    em!("⛲", "fountain", 1, "đài phun nước dai phun nuoc", "fountain", "fountain fountain dai phun nuoc dai phun nuoc"),
    em!("🖋", "fountain2", 3, "bút máy but may", "fountain pen", "fountain2 fountain pen but may but may"),
    em!("🏊", "freestyle", 5, "ba môn phối hợp bơi bơi tự do người bơi người đàn ông bơi lội thể thao vận động viên bơi lội ba mon phoi hop boi boi tu do", "freestyle person sport", "freestyle freestyle person sport ba mon phoi hop b"),
    em!("🍤", "fried", 5, "chiên món sốt cá cua tôm tôm tôm hùm chien mon sot ca cua tom tom", "fried prawn shrimp", "fried fried prawn shrimp chien mon sot ca cua tom "),
    em!("🍑", "fruit", 5, "đào hoa quả dao hoa qua", "fruit peach", "fruit fruit peach dao hoa qua dao hoa qua"),
    em!("🍐", "fruit2", 5, "hoa quả lê hoa qua le", "fruit pear", "fruit2 fruit pear hoa qua le hoa qua le"),
    em!("🍉", "fruit3", 5, "dưa hấu hoa quả dua hau hoa qua", "fruit watermelon", "fruit3 fruit watermelon dua hau hoa qua dua hau ho"),
    em!("🗻", "fuji", 3, "núi núi phú sĩ phú sĩ nui nui phu si phu si", "fuji mount mountain", "fuji fuji mount mountain nui nui phu si phu si nui"),
    em!("🌕", "full", 4, "mặt trăng trăng tròn tròn mat trang trang tron tron", "full moon space", "full full moon space mat trang trang tron tron mat"),
    em!("🍄", "fungus", 5, "nấm thực vật nam thuc vat", "fungus mushroom toadstool", "fungus fungus mushroom toadstool nam thuc vat nam "),
    em!("🏒", "game", 5, "băng gậy khúc côn cầu khúc côn cầu trên băng trận đấu bang gay khuc con cau", "game hockey ice", "game game hockey ice bang gay khuc con cau khuc co"),
    em!("🕹", "game2", 3, "cần điều khiển trò chơi trò chơi điện tử can dieu khien tro choi tro choi dien tu", "game joystick video", "game2 game joystick video can dieu khien tro choi "),
    em!("🌈", "gay", 4, "cầu vồng chuyển giới đồng tính lưỡng tính mưa thời tiết tự nhiên cau vong chuyen gioi dong tinh", "gay genderqueer glbt", "gay gay genderqueer glbt cau vong chuyen gioi dong"),
    em!("🪎", "gem", 7, "bạc chiến lợi phẩm đá quý đồ trang sức đồ vật có giá trị giải thưởng sự giàu có tiền vàng bac chien loi pham da quy", "gem gold jewels", "gem gem gold jewels bac chien loi pham da quy do t"),
    em!("♊", "gemini", 1, "cung hoàng đạo lá số tử vi song sinh song tử cung hoang dao la so tu vi song sinh", "gemini horoscope twins", "gemini gemini horoscope twins cung hoang dao la so"),
    em!("⬜", "geometric", 3, "hình học hình vuông hình vuông lớn màu trắng hinh hoc hinh vuong hinh vuong lon mau trang", "geometric large square", "geometric geometric large square hinh hoc hinh vuo"),
    em!("◻", "geometric2", 7, "hình học hình vuông hình vuông trung bình màu trắng hinh hoc hinh vuong hinh vuong trung binh mau trang", "geometric medium square", "geometric2 geometric medium square hinh hoc hinh v"),
    em!("◽", "geometric3", 7, "hình học hình vuông hình vuông nhỏ vừa màu trắng hinh hoc hinh vuong hinh vuong nho vua mau trang", "geometric medium-small square", "geometric3 geometric medium-small square hinh hoc "),
    em!("🔺", "geometric4", 3, "hình học màu đỏ tam giác màu đỏ trỏ lên trên hinh hoc mau do tam giac mau do tro len tren", "geometric pointed red", "geometric4 geometric pointed red hinh hoc mau do t"),
    em!("▫", "geometric5", 7, "hình học hình màu trắng hình vuông hình vuông màu trắng hình vuông nhỏ màu trắng hinh hoc hinh mau trang hinh vuong", "geometric small square", "geometric5 geometric small square hinh hoc hinh ma"),
    em!("🙋", "gesture", 1, "chọn tôi đi cử chỉ giơ tay nâng lên người giơ cao tay người vui vẻ giơ cao tay ở bên này tay tôi có thể giúp tôi muốn hỏi vui vẻ chon toi di cu chi gio tay", "gesture hand here", "gesture gesture hand here chon toi di cu chi gio t"),
    em!("🌖", "gibbous", 4, "cuối tháng mặt trăng trăng khuyết trăng khuyết cuối tháng cuoi thang mat trang trang khuyet", "gibbous moon space", "gibbous gibbous moon space cuoi thang mat trang tr"),
    em!("🌔", "gibbous2", 4, "mặt trăng trăng khuyết tròn dần mat trang trang khuyet tron dan", "gibbous moon space", "gibbous2 gibbous moon space mat trang trang khuyet"),
    em!("🦰", "ginger", 6, "tóc đỏ tóc màu cam đỏ tóc màu đỏ toc do toc mau cam do toc mau do", "ginger hair red", "ginger ginger hair red toc do toc mau cam do toc m"),
    em!("🔍", "glass", 3, "dụng cụ kính kính phóng đại nghiêng sang trái phóng đại tìm kiếm dung cu kinh kinh phong dai nghieng sang trai", "glass lab left", "glass glass lab left dung cu kinh kinh phong dai n"),
    em!("🥃", "glass2", 6, "cốc cốc vại ly đáy phẳng ngụm rượu rượu whisky coc coc vai ly day phang", "glass liquor scotch", "glass2 glass liquor scotch coc coc vai ly day phan"),
    em!("🌟", "glittery", 4, "chiếu sáng lấp lánh ngôi sao ngôi sao lấp lánh phát sáng chieu sang lap lanh ngoi sao", "glittery glow glowing", "glittery glittery glow glowing chieu sang lap lanh"),
    em!("🧤", "gloves", 6, "găng tay tay gang tay tay", "gloves hand", "gloves gloves hand gang tay tay gang tay tay"),
    em!("🥅", "goal", 6, "gôn khung thành lưới gon khung thanh luoi", "goal net", "goal goal net gon khung thanh luoi gon khung thanh"),
    em!("🦸", "good", 6, "anh hùng người người dơi nữ anh hùng siêu anh hùng siêu năng lực tốt anh hung nguoi nguoi doi", "good hero superhero", "good good hero superhero anh hung nguoi nguoi doi "),
    em!("🦳", "gray", 6, "bạc tóc trắng xám bac toc trang", "gray hair old", "gray gray hair old bac toc trang xam bac toc trang"),
    em!("🟩", "green", 7, "hình vuông hình vuông màu xanh lá cây màu xanh lá cây ô vuông xanh lá xanh lục hinh vuong hinh vuong mau xanh la cay mau xanh la cay", "green square", "green green square hinh vuong hinh vuong mau xanh "),
    em!("🫹", "grip", 7, "cầm chỉ đó này trái trung lập cam chi do", "grip left neutral", "grip grip left neutral cam chi do nay trai trung l"),
    em!("🫺", "grip2", 7, "cầm chỉ đó này phải trung lập cam chi do", "grip neutral point", "grip2 grip neutral point cam chi do nay phai trung"),
    em!("⛱", "ground", 1, "cái ô trên mặt đất chiếc ô mặt trời mưa nắng cai o tren mat dat chiec o mat troi", "ground rain sun", "ground ground rain sun cai o tren mat dat chiec o "),
    em!("🎸", "guitar", 5, "đàn ghi-ta nhạc nhạc cụ dan ghi-ta nhac nhac cu", "guitar instrument music", "guitar guitar instrument music dan ghi-ta nhac nha"),
    em!("🔫", "gun", 3, "dụng cụ súng súng gắn súng lục súng lục ổ quay súng nước vũ khí dung cu sung sung gan", "gun handgun pistol", "gun gun handgun pistol dung cu sung sung gan sung "),
    em!("🕋", "hajj", 3, "hồi giáo kaaba thuộc hồi giáo tôn giáo hoi giao kaaba thuoc hoi giao", "hajj islam kaaba", "hajj hajj islam kaaba hoi giao kaaba thuoc hoi gia"),
    em!("🔨", "hammer", 3, "búa dụng cụ sửa chữa bua dung cu sua chua", "hammer home improvement", "hammer hammer home improvement bua dung cu sua chu"),
    em!("⛏", "hammer2", 1, "búa búa chim dụng cụ khai mỏ bua bua chim dung cu", "hammer mining pick", "hammer2 hammer mining pick bua bua chim dung cu kh"),
    em!("⚒", "hammer3", 1, "búa búa chim búa và búa chim dụng cụ bua bua chim bua va bua chim", "hammer pick tool", "hammer3 hammer pick tool bua bua chim bua va bua c"),
    em!("🛠", "hammer4", 7, "búa búa và cờ lê chìa vặn cờ lê dụng cụ bua bua va co le chia van", "hammer spanner tool", "hammer4 hammer spanner tool bua bua va co le chia "),
    em!("👐", "hand", 2, "hai bàn tay đang xòe mở ra tay hai ban tay dang xoe mo ra tay", "hand hands hug", "hand hand hands hug hai ban tay dang xoe mo ra tay"),
    em!("🫲", "hand2", 7, "bàn tay bàn tay hướng sang bên trái bên trái sang trái ban tay ban tay huong sang ben trai ben trai", "hand handshake hold", "hand2 hand handshake hold ban tay ban tay huong sa"),
    em!("🫱", "hand3", 7, "bàn tay bàn tay hướng sang bên phải bên phải sang phải ban tay ban tay huong sang ben phai ben phai", "hand handshake hold", "hand3 hand handshake hold ban tay ban tay huong sa"),
    em!("✌", "hand4", 7, "chiến thắng chữ v tay tay chiến thắng v chien thang chu v tay", "hand peace v", "hand4 hand peace v chien thang chu v tay tay chien"),
    em!("✍", "hand5", 7, "bàn tay đang viết tay viết ban tay dang viet tay viet", "hand write writing", "hand5 hand write writing ban tay dang viet tay vie"),
    em!("🪂", "hangglide", 7, "dù dù kéo lượn nhảy dù du du keo luon", "hang-glide parachute parasail", "hangglide hang-glide parachute parasail du du keo "),
    em!("☮", "healing", 1, "biểu tượng hòa bình hòa bình bieu tuong hoa binh hoa binh", "healing peace peaceful", "healing healing peace peaceful bieu tuong hoa binh"),
    em!("❤️", "heart", 7, "cảm xúc tình yêu trái tim trái tim màu đỏ cam xuc tinh yeu trai tim love", "emotion heart love", "heart emotion heart love cam xuc tinh yeu trai tim"),
    em!("🧡", "heart2", 6, "màu cam trái tim màu cam mau cam trai tim mau cam", "143 heart orange", "heart2 143 heart orange mau cam trai tim mau cam m"),
    em!("🤍", "heart3", 6, "màu trắng trái tim trái tim màu trắng mau trang trai tim trai tim mau trang", "143 heart white", "heart3 143 heart white mau trang trai tim trai tim"),
    em!("💌", "heart4", 2, "lá thư thư thư tình trái tim yêu la thu thu thu tinh", "heart letter love", "heart4 heart letter love la thu thu thu tinh trai "),
    em!("😍", "heart_eyes", 1, "cười lãng mạn mắt mặt mặt cười mắt hình trái tim yêu cuoi lang man mat", "143 bae eye", "heart_eyes 143 bae eye cuoi lang man mat mat mat c"),
    em!("➖", "heavy", 7, "- − dấu toán trừ - − dau", "- − heavy", "heavy - − heavy - − dau toan tru - − dau"),
    em!("🌿", "herb", 4, "lá cây thảo mộc la cay thao moc", "herb leaf plant", "herb herb leaf plant la cay thao moc la cay thao m"),
    em!("🔊", "high", 3, "âm lượng loa cao lớn am luong loa cao lon", "high loud music", "high high loud music am luong loa cao lon am luong"),
    em!("🚄", "highspeed", 7, "đường sắt tàu cao tốc tàu cao tốc nhật bản tàu hỏa tốc độ duong sat tau cao toc tau cao toc nhat ban", "high-speed railway shinkansen", "highspeed high-speed railway shinkansen duong sat "),
    em!("🛣", "highway", 7, "đường đường cao tốc duong duong cao toc", "highway motorway road", "highway highway motorway road duong duong cao toc "),
    em!("🕉", "hindu", 3, "hindu om tôn giáo hindu om ton giao", "hindu om religion", "hindu hindu om religion hindu om ton giao hindu om"),
    em!("🛕", "hindu2", 7, "đền hin đu hin-đu hindu den hin du hin-du", "hindu temple", "hindu2 hindu temple den hin du hin-du hindu den hi"),
    em!("🕳", "hole", 3, "lỗ lo", "hole", "hole hole lo lo"),
    em!("◅", "hollow", 7, "con trỏ rỗng hướng sang trái con tro rong huong sang trai", "hollow left-pointing pointer", "hollow hollow left-pointing pointer con tro rong h"),
    em!("△", "hollow10", 7, "hình tam giác rỗng hướng lên hinh tam giac rong huong len", "hollow triangle up-pointing", "hollow10 hollow triangle up-pointing hinh tam giac"),
    em!("◃", "hollow2", 7, "hình tam giác nhỏ rỗng hướng sang trái hinh tam giac nho rong huong sang trai", "hollow left-pointing small", "hollow2 hollow left-pointing small hinh tam giac n"),
    em!("◁", "hollow3", 7, "hình tam giác rỗng hướng sang trái hinh tam giac rong huong sang trai", "hollow left-pointing triangle", "hollow3 hollow left-pointing triangle hinh tam gia"),
    em!("▻", "hollow4", 7, "con trỏ rỗng hướng sang phải con tro rong huong sang phai", "hollow pointer right-pointing", "hollow4 hollow pointer right-pointing con tro rong"),
    em!("◳", "hollow5", 7, "hình vuông rỗng góc phần tư phía trên bên phải hinh vuong rong goc phan tu phia tren ben phai", "hollow quadrant right", "hollow5 hollow quadrant right hinh vuong rong goc "),
    em!("▭", "hollow6", 7, "hình chữ nhật rỗng hinh chu nhat rong", "hollow rectangle", "hollow6 hollow rectangle hinh chu nhat rong hinh c"),
    em!("▹", "hollow7", 7, "hình tam giác nhỏ rỗng hướng sang phải hinh tam giac nho rong huong sang phai", "hollow right-pointing small", "hollow7 hollow right-pointing small hinh tam giac "),
    em!("▷", "hollow8", 7, "hình tam giác rỗng hướng sang phải hinh tam giac rong huong sang phai", "hollow right-pointing triangle", "hollow8 hollow right-pointing triangle hinh tam gi"),
    em!("▵", "hollow9", 7, "hình tam giác nhỏ rỗng hướng lên hinh tam giac nho rong huong len", "hollow small triangle", "hollow9 hollow small triangle hinh tam giac nho ro"),
    em!("🛖", "home", 7, "lều tròn nhà nhà tròn túp lều leu tron nha nha tron", "home house hut", "home home house hut leu tron nha nha tron tup leu "),
    em!("🔧", "home2", 3, "chìa vặn cờ lê dụng cụ chia van co le dung cu", "home improvement spanner", "home2 home improvement spanner chia van co le dung"),
    em!("🚥", "horizontal", 7, "biển báo đèn đèn giao thông ngang giao thông bien bao den den giao thong ngang", "horizontal intersection light", "horizontal horizontal intersection light bien bao "),
    em!("📯", "horn", 2, "bưu chính bưu điện kèn kèn bưu chính buu chinh buu dien ken", "horn post postal", "horn horn post postal buu chinh buu dien ken ken b"),
    em!("♌", "horoscope", 1, "cung hoàng đạo lá số tử vi sư tử sư tử cung hoang dao la so tu vi su tu", "horoscope leo lion", "horoscope horoscope leo lion cung hoang dao la so "),
    em!("♏", "horoscope2", 1, "bọ cạp bọ cạp cung bọ cạp cung hoàng đạo lá số tử vi thiên yết bo cap bo cap cung bo cap", "horoscope scorpio scorpion", "horoscope2 horoscope scorpio scorpion bo cap bo ca"),
    em!("♍", "horoscope3", 1, "cung hoàng đạo lá số tử vi xử nữ cung hoang dao la so tu vi xu nu", "horoscope virgo zodiac", "horoscope3 horoscope virgo zodiac cung hoang dao l"),
    em!("🏇", "horse", 5, "cuộc đua đua ngựa ngựa ngựa đua người cưỡi ngựa đua cuoc dua dua ngua ngua", "horse jockey racehorse", "horse horse jockey racehorse cuoc dua dua ngua ngu"),
    em!("♨", "hot", 1, "hơi nước nóng suối suối nước nóng hoi nuoc nong suoi", "hot hotsprings springs", "hot hot hotsprings springs hoi nuoc nong suoi suoi"),
    em!("🌶", "hot2", 4, "nóng ớt quả ớt nong ot qua ot", "hot pepper", "hot2 hot pepper nong ot qua ot nong ot qua ot"),
    em!("🏘", "house", 5, "những ngôi nhà nhung ngoi nha", "house houses", "house house houses nhung ngoi nha nhung ngoi nha"),
    em!("⛸", "ice", 1, "băng giày trượt băng bang giay truot bang", "ice skate skating", "ice ice skate skating bang giay truot bang bang gi"),
    em!("🔏", "ink", 3, "bút khóa khóa với bút mực ngòi bút riêng tư but khoa khoa voi but", "ink lock locked", "ink ink lock locked but khoa khoa voi but muc ngoi"),
    em!("🔢", "input", 3, "1234 nhập số 1234 nhap so", "1234 input numbers", "input 1234 input numbers 1234 nhap so 1234 nhap so"),
    em!("🎹", "instrument", 5, "bàn phím đàn piano nhạc nhạc cụ phím đàn ban phim dan piano nhac", "instrument keyboard music", "instrument instrument keyboard music ban phim dan "),
    em!("🎷", "instrument2", 5, "kèn saxophone nhạc nhạc cụ ken saxophone nhac nhac cu", "instrument music sax", "instrument2 instrument music sax ken saxophone nha"),
    em!("🎺", "instrument3", 5, "kèn trumpet nhạc nhạc cụ ken trumpet nhac nhac cu", "instrument music trumpet", "instrument3 instrument music trumpet ken trumpet n"),
    em!("🎻", "instrument4", 5, "đàn violin nhạc nhạc cụ dan violin nhac nhac cu", "instrument music violin", "instrument4 instrument music violin dan violin nha"),
    em!("☘", "irish", 1, "ai-len cỏ ba lá thực vật ai-len co ba la thuc vat", "irish plant shamrock", "irish irish plant shamrock ai-len co ba la thuc va"),
    em!("🕌", "islam", 3, "hồi giáo nhà thờ hồi giáo thuộc hồi giáo tôn giáo hoi giao nha tho hoi giao thuoc hoi giao", "islam masjid mosque", "islam islam masjid mosque hoi giao nha tho hoi gia"),
    em!("🗾", "japan", 3, "bản đồ bản đồ nhật bản nhật bản ban do ban do nhat ban nhat ban", "japan map", "japan japan map ban do ban do nhat ban nhat ban ba"),
    em!("🕍", "jew", 3, "đền do thái giáo đường do thái người do thái tôn giáo den do thai giao duong do thai", "jew jewish judaism", "jew jew jewish judaism den do thai giao duong do t"),
    em!("😂", "joy", 1, "cười cười chảy nước mắt hài thật mặt mặt cười với nước mắt vui sướng nước mắt vui đấy vui sướng cuoi cuoi chay nuoc mat hai that haha lol", "crying face feels", "joy crying face feels cuoi cuoi chay nuoc mat hai "),
    em!("🎤", "karaoke", 5, "âm thanh hát karaoke micrô nhạc am thanh hat karaoke", "karaoke mic microphone", "karaoke karaoke mic microphone am thanh hat karaok"),
    em!("🔑", "key", 3, "chìa khóa khóa mật khẩu chia khoa khoa mat khau", "key keys lock", "key key keys lock chia khoa khoa mat khau chia kho"),
    em!("🛴", "kick", 7, "đẩy xe hẩy day xe hay", "kick scooter", "kick kick scooter day xe hay day xe hay"),
    em!("🧎", "kneel", 6, "đang quỳ người quỳ quỳ quỳ gối dang quy nguoi quy quy", "kneel kneeling knees", "kneel kneel kneeling knees dang quy nguoi quy quy "),
    em!("🏷", "label", 5, "nhãn nhan", "label tag", "label label tag nhan nhan"),
    em!("💻", "laptop", 2, "cá nhân máy tính máy tính xách tay pc ca nhan may tinh may tinh xach tay", "computer laptop office", "laptop computer laptop office ca nhan may tinh may"),
    em!("🌗", "last", 4, "mặt trăng phần tư trăng hạ huyền mat trang phan tu trang ha huyen", "last moon quarter", "last last moon quarter mat trang phan tu trang ha "),
    em!("🦥", "lazy", 6, "chậm con lười đủng đỉnh lười cham con luoi dung dinh", "lazy sloth slow", "lazy lazy sloth slow cham con luoi dung dinh luoi "),
    em!("📒", "ledger", 2, "sổ cái sổ ghi chép so cai so ghi chep", "ledger notebook", "ledger ledger notebook so cai so ghi chep so cai s"),
    em!("🎚", "level", 5, "mức nhạc thanh trượt thanh trượt mức muc nhac thanh truot", "level music slider", "level level music slider muc nhac thanh truot than"),
    em!("🗽", "liberty", 3, "bức tượng new ny nyc tự do tượng nữ thần tự do buc tuong new ny", "liberty liberty new", "liberty liberty liberty new buc tuong new ny nyc t"),
    em!("🏻", "light", 5, "loại 1–2 màu da màu da sáng loai 1–2 mau da mau da sang", "1–2 light skin", "light 1–2 light skin loai 1–2 mau da mau da sa"),
    em!("🖇", "link", 3, "kẹp giấy kẹp giấy được nối nối kep giay kep giay duoc noi noi", "link linked paperclip", "link link linked paperclip kep giay kep giay duoc "),
    em!("🔗", "link2", 3, "mắt xích mat xich", "link links", "link2 link links mat xich mat xich"),
    em!("📍", "location", 2, "đinh ghim đinh ghim hình tròn ghim dinh ghim dinh ghim hinh tron ghim", "location map pin", "location location map pin dinh ghim dinh ghim hinh"),
    em!("🪵", "log", 7, "gỗ gỗ xẻ khúc gỗ go go xe khuc go", "log lumber timber", "log log lumber timber go go xe khuc go go go xe kh"),
    em!("🔈", "low", 3, "âm lượng loa thấp âm thanh nhẹ nhỏ am luong loa thap am thanh nhe", "low soft sound", "low low soft sound am luong loa thap am thanh nhe "),
    em!("🫰", "lt3", 7, "bàn tay với ngón trỏ và ngón cái bắt chéo búng tay đắt tiền tiền bạc tình yêu trái tim ban tay voi ngon tro va ngon cai bat cheo bung tay dat tien", "&lt;3 crossed expensive", "lt3 &lt;3 crossed expensive ban tay voi ngon tro v"),
    em!("🫶", "lt32", 7, "hai bàn tay tạo hình trái tim yêu hai ban tay tao hinh trai tim yeu", "&lt;3 hands heart", "lt32 &lt;3 hands heart hai ban tay tao hinh trai t"),
    em!("🛷", "luge", 7, "đi xe trượt tuyết tuyết xe trượt tuyết di xe truot tuyet tuyet xe truot tuyet", "luge sled sledge", "luge luge sled sledge di xe truot tuyet tuyet xe t"),
    em!("✨", "magic", 7, "ánh lấp lánh kỳ diệu lấp lánh ngôi sao anh lap lanh ky dieu lap lanh", "* magic sparkle", "magic * magic sparkle anh lap lanh ky dieu lap lan"),
    em!("🪄", "magic2", 7, "gậy thần ma thuật phù thủy thầy phù thủy gay than ma thuat phu thuy", "magic magician wand", "magic2 magic magician wand gay than ma thuat phu t"),
    em!("📮", "mail", 2, "hòm thư hộp thư thư hom thu hop thu thu", "mail mailbox postbox", "mail mail mailbox postbox hom thu hop thu thu hom "),
    em!("🪞", "makeup", 7, "gương gương phản xạ phản ánh phản chiếu phản xạ trang điểm guong guong phan xa phan anh", "makeup mirror reflection", "makeup makeup mirror reflection guong guong phan x"),
    em!("♂", "male", 1, "đàn ông ký hiệu nam dan ong ky hieu nam", "male man sign", "male male man sign dan ong ky hieu nam dan ong ky "),
    em!("🗺", "map", 3, "bản đồ bản đồ thế giới thế giới ban do ban do the gioi the gioi", "map world", "map map world ban do ban do the gioi the gioi ban "),
    em!("🫍", "marine", 7, "biển cá voi đại dương bien ca voi dai duong", "marine ocean whale", "marine marine ocean whale bien ca voi dai duong bi"),
    em!("❔", "mark", 7, "chấm chấm câu dấu chấm hỏi màu trắng dấu hỏi mờ cham cham cau dau cham hoi mau trang", "? mark outlined", "mark ? mark outlined cham cham cau dau cham hoi ma"),
    em!("❓", "mark2", 7, "chấm câu dấu dấu chấm hỏi hỏi cham cau dau dau cham hoi", "? mark punctuation", "mark2 ? mark punctuation cham cau dau dau cham hoi"),
    em!("™", "mark3", 7, "dấu nhãn hiệu tm dau nhan hieu tm", "mark tm trade", "mark3 mark tm trade dau nhan hieu tm dau nhan hieu"),
    em!("🏽", "medium", 5, "loại 4 màu da màu da trung bình loai 4 mau da mau da trung binh", "4 medium skin", "medium 4 medium skin loai 4 mau da mau da trung bi"),
    em!("🔉", "medium2", 3, "âm lượng loa trung bình âm thanh trung bình am luong loa trung binh am thanh trung binh", "medium sound speaker", "medium2 medium sound speaker am luong loa trung bi"),
    em!("🏾", "mediumdark", 5, "loại 5 màu da màu da tối trung bình loai 5 mau da mau da toi trung binh", "5 medium-dark skin", "mediumdark 5 medium-dark skin loai 5 mau da mau da"),
    em!("🏼", "mediumlight", 5, "loại 3 màu da màu da sáng trung bình loai 3 mau da mau da sang trung binh", "3 medium-light skin", "mediumlight 3 medium-light skin loai 3 mau da mau "),
    em!("🚇", "metro", 7, "di chuyển tàu điện tàu điện ngầm di chuyen tau dien tau dien ngam", "metro subway travel", "metro metro subway travel di chuyen tau dien tau d"),
    em!("🌮", "mexican", 4, "bánh mexico bánh taco banh mexico banh taco", "mexican taco", "mexican mexican taco banh mexico banh taco banh me"),
    em!("🎙", "mic", 5, "micrô micrô phòng thu âm nhạc phòng thu micro micro phong thu am nhac", "mic microphone music", "mic mic microphone music micro micro phong thu am "),
    em!("🌌", "milky", 4, "dải ngân hà vũ trụ dai ngan ha vu tru", "milky space way", "milky milky space way dai ngan ha vu tru dai ngan "),
    em!("🚝", "monorail", 7, "đường một ray xe cộ duong mot ray xe co", "monorail vehicle", "monorail monorail vehicle duong mot ray xe co duon"),
    em!("🌄", "morning", 4, "bình minh bình minh trên núi buổi sáng mặt trời núi binh minh binh minh tren nui buoi sang", "morning mountains over", "morning morning mountains over binh minh binh minh"),
    em!("🌅", "morning2", 4, "bình minh buổi sáng mặt trời thiên nhiên binh minh buoi sang mat troi", "morning nature sun", "morning2 morning nature sun binh minh buoi sang ma"),
    em!("🛵", "motor", 7, "mô tơ xe tay ga mo to xe tay ga", "motor scooter", "motor motor scooter mo to xe tay ga mo to xe tay g"),
    em!("🏍", "motorcycle", 5, "đua xe xe máy dua xe xe may", "motorcycle racing", "motorcycle motorcycle racing dua xe xe may dua xe "),
    em!("⛰", "mountain", 1, "núi nui", "mountain", "mountain mountain nui nui"),
    em!("🎶", "music", 5, "các nốt nhạc nhạc nốt nhạc cac not nhac nhac not nhac", "music musical note", "music music musical note cac not nhac nhac not nha"),
    em!("🎼", "music2", 5, "bản nhạc khuông nhạc nhạc ban nhac khuong nhac nhac", "music musical note", "music2 music musical note ban nhac khuong nhac nha"),
    em!("🎵", "music3", 5, "nhạc nốt nhạc nhac not nhac", "music musical note", "music3 music musical note nhac not nhac nhac not n"),
    em!("🔇", "mute", 3, "cái loa im lặng không ồn ào tắt loa tắt tiếng cai loa im lang khong on ao", "mute muted quiet", "mute mute muted quiet cai loa im lang khong on ao "),
    em!("🏞", "national", 5, "công viên công viên quốc gia cong vien cong vien quoc gia", "national park", "national national park cong vien cong vien quoc gi"),
    em!("🌊", "nature", 4, "đại dương nước sóng dai duong nuoc song", "nature ocean surf", "nature nature ocean surf dai duong nuoc song dai d"),
    em!("🧵", "needle", 6, "kim may ổng chỉ sợi chỉ xâu kim may ong chi", "needle sewing spool", "needle needle sewing spool kim may ong chi soi chi"),
    em!("🗞", "news", 3, "báo báo giấy cuộn tạp chí tờ báo được cuộn tròn bao bao giay cuon", "news newspaper paper", "news news newspaper paper bao bao giay cuon tap ch"),
    em!("🌃", "night", 4, "đêm đêm có sao sao dem dem co sao sao", "night star stars", "night night star stars dem dem co sao sao dem dem "),
    em!("🗒", "note", 3, "gáy xoắn ghi chú sổ sổ ghi chú gáy xoắn gay xoan ghi chu so", "note notepad pad", "note note notepad pad gay xoan ghi chu so so ghi c"),
    em!("📓", "notebook", 2, "sổ ghi chép so ghi chep", "notebook", "notebook notebook so ghi chep so ghi chep"),
    em!("🛑", "octagonal", 7, "bát giác dừng ký hiệu ký hiệu dừng bat giac dung ky hieu", "octagonal sign stop", "octagonal octagonal sign stop bat giac dung ky hie"),
    em!("👌", "ok", 7, "bàn tay làm dấu ok chắc chắn rồi được ok ok nha tay tuyệt ban tay lam dau ok chac chan roi duoc", "awesome bet dope", "ok awesome bet dope ban tay lam dau ok chac chan r"),
    em!("📼", "old", 2, "băng vhs video bang vhs video", "old school tape", "old old school tape bang vhs video bang vhs video"),
    em!("🟧", "orange", 7, "da cam hình vuông hình vuông màu cam màu cam ô vuông da cam hinh vuong hinh vuong mau cam", "orange square", "orange orange square da cam hinh vuong hinh vuong "),
    em!("🖌", "paintbrush", 3, "cọ vẽ tranh tranh vẽ co ve tranh tranh ve", "paintbrush painting", "paintbrush paintbrush painting co ve tranh tranh v"),
    em!("🧻", "paper", 6, "cuộn giấy giấy toilet giấy vệ sinh cuon giay giay toilet giay ve sinh", "paper roll toilet", "paper paper roll toilet cuon giay giay toilet giay"),
    em!("📜", "paper2", 2, "cuộn giấy cuộn sách giấy cuon giay cuon sach giay", "paper scroll", "paper2 paper scroll cuon giay cuon sach giay cuon "),
    em!("📎", "paperclip", 2, "kẹp giấy kep giay", "paperclip", "paperclip paperclip kep giay kep giay"),
    em!("🎉", "party", 5, "buổi tiệc lễ kỷ niệm pháo bông sinh nhật pháo giấy buổi tiệc buoi tiec le ky niem phao bong sinh nhat tada chucmung", "awesome birthday celebrate", "party awesome birthday celebrate buoi tiec le ky n"),
    em!("🛳", "passenger", 7, "hành khách tàu chở khách tàu thủy hanh khach tau cho khach tau thuy", "passenger ship", "passenger passenger ship hanh khach tau cho khach "),
    em!("✏", "pencil", 7, "bút chì văn phòng phẩm but chi van phong pham", "pencil", "pencil pencil but chi van phong pham but chi van p"),
    em!("🤽", "person", 6, "bơi lội bóng người chơi bóng dưới nước người chơi bóng nước nước thể thao dưới nước boi loi bong nguoi choi bong duoi nuoc", "person playing polo", "person person playing polo boi loi bong nguoi choi"),
    em!("🧍", "person2", 6, "đang đứng đứng người đứng dang dung dung nguoi dung", "person stand standing", "person2 person stand standing dang dung dung nguoi"),
    em!("👳", "person3", 2, "khăn turban khăn xếp người đội khăn xếp khan turban khan xep nguoi doi khan xep", "person turban wearing", "person3 person turban wearing khan turban khan xep"),
    em!("👰", "person4", 2, "cô dâu cô dâu với khăn voan cưới khăn voan mạng che mặt người người đội khăn voan co dau co dau voi khan voan cuoi", "person veil wedding", "person4 person veil wedding co dau co dau voi khan"),
    em!("☎", "phone", 1, "điện thoại điện thoại bàn dien thoai dien thoai ban", "phone telephone", "phone phone telephone dien thoai dien thoai ban di"),
    em!("🛐", "place", 7, "nơi thờ phụng tôn giáo tôn sùng noi tho phung ton giao ton sung", "place pray religion", "place place pray religion noi tho phung ton giao t"),
    em!("🪐", "planet", 7, "hành tinh hành tinh có vành đai bao quanh sao thổ sao thổ thần nông thần nông thổ tinh thổ tinh hanh tinh hanh tinh co vanh dai bao quanh sao tho", "planet ringed saturn", "planet planet ringed saturn hanh tinh hanh tinh co"),
    em!("🏵", "plant", 5, "nơ hoa hồng thực vật no hoa hong thuc vat", "plant rosette", "plant plant rosette no hoa hong thuc vat no hoa ho"),
    em!("🌱", "plant2", 4, "cây giống cây non nảy mầm non thực vật cay giong cay non nay mam", "plant sapling seedling", "plant2 plant sapling seedling cay giong cay non na"),
    em!("➕", "plus", 7, "+ cộng dấu toán + cong dau", "+ plus", "plus + plus + cong dau toan + cong dau"),
    em!("🙏", "pray", 1, "cảm ơn cầu nguyện chắp tay hỏi làm ơn tay cam on cau nguyen chap tay camon thanks ty", "appreciate ask beg", "pray appreciate ask beg cam on cau nguyen chap tay"),
    em!("🤰", "pregnant", 6, "mang thai người phụ nữ có thai phụ nữ phụ nữ mang thai mang thai nguoi phu nu co thai phu nu", "pregnant woman", "pregnant pregnant woman mang thai nguoi phu nu co "),
    em!("🟪", "purple", 7, "hình vuông hình vuông màu tím màu tía màu tím ô vuông hinh vuong hinh vuong mau tim mau tia", "purple square", "purple purple square hinh vuong hinh vuong mau tim"),
    em!("☢", "radioactive", 1, "ký hiệu phóng xạ ky hieu phong xa", "radioactive sign", "radioactive radioactive sign ky hieu phong xa ky h"),
    em!("🚉", "railway", 7, "đường sắt ga tàu tàu hỏa duong sat ga tau tau hoa", "railway station train", "railway railway station train duong sat ga tau tau"),
    em!("🚟", "railway2", 7, "đường sắt đường sắt trên cao treo duong sat duong sat tren cao treo", "railway suspension", "railway2 railway suspension duong sat duong sat tr"),
    em!("🛤", "railway3", 7, "đường ray tàu hỏa duong ray tau hoa", "railway track train", "railway3 railway track train duong ray tau hoa duo"),
    em!("🍜", "ramen", 5, "bát đũa mỳ mỳ ramen nóng hổi phở súp thức ăn bat dua my pho", "bowl chopsticks food", "ramen bowl chopsticks food bat dua my my ramen non"),
    em!("🪒", "razor", 7, "cạo râu dao cạo dao cạo râu sắc cao rau dao cao dao cao rau", "razor sharp shave", "razor razor sharp shave cao rau dao cao dao cao ra"),
    em!("♻", "recycle", 1, "biểu tượng tái chế tái chế bieu tuong tai che tai che", "recycle recycling symbol", "recycle recycle recycling symbol bieu tuong tai ch"),
    em!("⛩", "religion", 1, "đền thờ đền thờ nhật bản thần đạo tôn giáo den tho den tho nhat ban than dao", "religion shinto shrine", "religion religion shinto shrine den tho den tho nh"),
    em!("🚀", "rocket", 7, "di chuyển không gian phóng tên lửa di chuyen khong gian phong", "launch rocket rockets", "rocket launch rocket rockets di chuyen khong gian "),
    em!("🛰", "satellite", 7, "vệ tinh vũ trụ ve tinh vu tru", "satellite space", "satellite satellite space ve tinh vu tru ve tinh v"),
    em!("🦂", "scorpio", 6, "bọ cạp cung bọ cạp cung hoàng đạo bo cap cung bo cap cung hoang dao", "scorpio scorpion scorpius", "scorpio scorpio scorpion scorpius bo cap cung bo c"),
    em!("🛡", "shield", 7, "cái khiên vũ khí cai khien vu khi", "shield weapon", "shield shield weapon cai khien vu khi cai khien vu"),
    em!("🚿", "shower", 7, "nước vòi hoa sen nuoc voi hoa sen", "shower water", "shower shower water nuoc voi hoa sen nuoc voi hoa "),
    em!("⛷", "ski", 1, "người trượt tuyết trượt tuyết tuyết nguoi truot tuyet truot tuyet tuyet", "ski skier snow", "ski ski skier snow nguoi truot tuyet truot tuyet t"),
    em!("🎿", "ski2", 5, "thể thao trượt tuyết tuyết ván trượt tuyết the thao truot tuyet tuyet", "ski skis snow", "ski2 ski skis snow the thao truot tuyet tuyet van "),
    em!("🏂", "ski3", 5, "người trượt ván tuyết trượt tuyết tuyết ván trượt tuyết nguoi truot van tuyet truot tuyet tuyet", "ski snow snowboard", "ski3 ski snow snowboard nguoi truot van tuyet truo"),
    em!("😄", "smile", 1, "cười mắt mặt mặt cười miệng há mắt cười miệng mở cuoi mat mat", "eye eyes face", "smile eye eyes face cuoi mat mat mat cuoi mieng ha"),
    em!("🧦", "socks", 6, "bít tất tất vớ bit tat tat vo", "socks stocking", "socks socks stocking bit tat tat vo bit tat tat vo"),
    em!("❇", "sparkle", 7, "lấp lánh lap lanh", "* sparkle", "sparkle * sparkle lap lanh lap lanh"),
    em!("🕸", "spider", 3, "mạng nhện nhện mang nhen nhen", "spider web", "spider spider web mang nhen nhen mang nhen nhen"),
    em!("🏟", "stadium", 5, "sân vận động san van dong", "stadium", "stadium stadium san van dong san van dong"),
    em!("⭐", "star", 3, "ngôi sao sao thiên văn ngoi sao sao thien van", "astronomy medium star", "star astronomy medium star ngoi sao sao thien van "),
    em!("😎", "sunglasses", 1, "kính mặt mặt cười đeo kính mặt trời phong cách sáng kinh mat mat cuoi deo kinh ngau cool", "awesome beach bright", "sunglasses awesome beach bright kinh mat mat cuoi "),
    em!("⚧", "symbol", 1, "biểu tượng chuyển giới người chuyển giới bieu tuong chuyen gioi nguoi chuyen gioi", "symbol transgender", "symbol symbol transgender bieu tuong chuyen gioi n"),
    em!("📺", "television", 2, "tivi tv video tivi tv video", "television tv video", "television television tv video tivi tv video tivi "),
    em!("🌡", "thermometer", 4, "nhiệt kế thời tiết nhiet ke thoi tiet", "thermometer weather", "thermometer thermometer weather nhiet ke thoi tiet"),
    em!("🤔", "thinking", 6, "đang suy nghĩ mặt mặt suy nghĩ dang suy nghi mat mat suy nghi think", "chin consider face", "thinking chin consider face dang suy nghi mat mat "),
    em!("👎", "thumbsdown", 2, "-1 dấu ra hiệu từ chối không thích ngón tay cái tay xuống -1 dau ra hieu tu choi khong thich dislike", "-1 bad dislike", "thumbsdown -1 bad dislike -1 dau ra hieu tu choi k"),
    em!("👍", "thumbsup", 2, "+1 dấu ra hiệu đồng ý lên ngón tay cái tay +1 dau ra hieu dong y len like", "+1 good hand", "thumbsup +1 good hand +1 dau ra hieu dong y len ng"),
    em!("🗼", "tokyo", 3, "tháp tokyo thap tokyo", "tokyo tower", "tokyo tokyo tower thap tokyo thap tokyo"),
    em!("🚜", "tractor", 7, "máy kéo xe cộ may keo xe co", "tractor vehicle", "tractor tractor vehicle may keo xe co may keo xe c"),
    em!("🚊", "tram", 7, "ô tô điện xe điện o to dien xe dien", "tram trolleybus", "tram tram trolleybus o to dien xe dien o to dien x"),
    em!("🇻🇳", "vn", 7, "vietnam co vn quoc ky vietnam co vn quoc ky", "vietnam flag vn", "vn vietnam flag vn vietnam co vn quoc ky vietnam c"),
    em!("⚠️", "warning", 1, "cảnh báo thận trọng canh bao than trong warn", "caution warning", "warning caution warning canh bao than trong canh b"),
    em!("👋", "wave", 7, "chào chào nhé có ai ở đó không? đang vẫy tay vẫy vẫy tay nè xin chào chao chao nhe co ai o do khong?", "bye cya g2g", "wave bye cya g2g chao chao nhe co ai o do khong? d"),
    em!("❌", "x", 7, "dấu dấu gạch chéo hủy nhân x dau dau gach cheo huy no", "× cancel cross", "x × cancel cross dau dau gach cheo huy nhan x dau"),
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
    ("-_-", &["😶", "🤖"]),
    (":'(", &["😢", "😭"]),
    (":-(", &["🤢", "😢"]),
    (":-)", &["😄", "😁"]),
    (":-*", &["😘"]),
    (":-D", &["😁", "😄"]),
    (":-P", &["😜"]),
    (":o)", &["😎"]),
    (";-)", &["😉"]),
    (";o)", &["😄", "😇"]),
    ("</3", &["💔"]),
    (">:(", &["😡", "😠"]),
    (":(", &["🤢", "🫤", "😢"]),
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
