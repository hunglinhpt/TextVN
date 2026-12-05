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
    /// Từ khoá tiếng Việt CHỈ để hiển thị: các cụm có dấu cách nhau ", " (E156 — tìm kiếm dùng `hay`).
    pub vi: &'static str,
    /// Từ khóa tiếng Anh (chữ thường).
    pub en: &'static str,
    /// Chuỗi tìm kiếm fold không dấu: shortcode + từ khoá EN + MỌI từ khoá VI + alias, từ duy nhất,
    /// trần 400 byte theo ranh giới từ (E156 — trước cắt 50 byte làm mất từ khoá VI).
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
    em!("💯", "100", 2, "100, điểm, một trăm, toàn bộ", "hundred points", "100 a+ agree diem mot tram toan bo"),
    em!("🥇", "1st", 6, "huy chương vàng, nhất", "1st place medal", "1st first gold huy chuong vang nhat"),
    em!("🥈", "2nd", 6, "hai, huy chương bạc", "2nd place medal", "2nd medal place bac hai huy chuong"),
    em!("🥉", "3rd", 6, "ba, huy chương đồng", "3rd place medal", "3rd bronze medal ba dong huy chuong"),
    em!("🎱", "8ball", 5, "bi-a 8 bóng, bida, quả bóng, tám, trò chơi", "pool 8 ball", "8ball 8 ball bi-a bong bida qua tam tro choi"),
    em!("🆎", "ab", 7, "nhóm máu ab, nút ab (nhóm máu)", "ab button (blood type)", "ab blood button nhom mau nut"),
    em!("🧮", "abacus", 6, "bàn tính, tính toán", "abacus", "abacus calculation calculator ban tinh toan"),
    em!("🔤", "abc", 3, "abc, bảng chữ cái, nhập chữ cái la tinh", "input latin letters", "abc alphabet input bang chu cai la tinh nhap"),
    em!("🔠", "abcd", 3, "abcd, nhập chữ hoa la tinh", "input latin uppercase", "abcd input latin chu hoa la tinh nhap"),
    em!("👊", "absolutely", 7, "cú đấm, nắm đấm, nắm tay, siết chặt", "oncoming fist", "absolutely agree boom cu dam nam tay siet chat"),
    em!("🧽", "absorbing", 6, "bọt biển, hấp thụ, hút, làm sạch, vệ sinh, xốp", "sponge", "absorbing cleaning porous bot bien hap thu hut lam sach ve sinh xop"),
    em!("🉑", "acceptable", 7, "chữ tượng hình, nút tiếng nhật “có thể chấp nhận”", "japanese “acceptable” button", "acceptable button ideograph co the chap nhan chu tuong hinh nut tieng nhat"),
    em!("♿", "access", 1, "biểu tượng xe lăn, lối vào, người khuyết tật", "wheelchair symbol", "access handicap symbol bieu tuong xe lan loi vao nguoi khuyet tat"),
    em!("🦻", "accessibility", 6, "hỗ trợ tiếp cận, nặng tai, tai đeo thiết bị trợ thính", "ear with hearing aid", "accessibility aid ear ho tro tiep can nang tai deo thiet bi thinh"),
    em!("🫗", "accident", 7, "đổ chất lỏng, đồ uống, ly thủy tinh, tràn, trống rỗng", "pouring liquid", "accident drink empty do chat long uong ly thuy tinh tran trong rong"),
    em!("🪗", "accordion", 7, "accordion, âm nhạc, buổi hòa nhạc, hộp bóp, nhạc cụ, phong cầm", "accordion", "accordion box concertina am nhac buoi hoa hop bop cu phong cam"),
    em!("🧾", "accounting", 6, "biên nhận, chứng từ, ghi sổ sách, giấy tờ chứng thực, hóa đơn, kế toán", "receipt", "accounting bookkeeping evidence bien nhan chung tu ghi so sach giay to thuc hoa don ke toan"),
    em!("🤹", "act", 6, "cân bằng, đa năng, đa nhiệm, giữ thăng bằng, kỹ năng, người đàn ông tung hứng, người tung hứng", "person juggling", "act balance balancing can bang da nang nhiem giu thang ky nguoi dan ong tung hung"),
    em!("🎬", "action", 5, "bảng clapper, diễn, phim", "clapper board", "action board clapper bang dien phim"),
    em!("🤸", "active", 6, "hào hứng, lăng nghiêng, người nhào lộn, thể dục dụng cụ, vui vẻ", "person cartwheeling", "active cartwheel cartwheeling hao hung lang nghieng nguoi nhao lon the duc dung cu vui ve"),
    em!("🎭", "actor", 5, "mặt nạ, nghệ thuật biểu diễn, nhà hát", "performing arts", "actor actress art bieu dien mat na nghe thuat nha hat"),
    em!("📢", "address", 2, "địa chỉ công cộng, loa phát thanh, loa phóng thanh, lớn", "loudspeaker", "address communication loud dia chi cong loa phat thanh phong lon"),
    em!("🩹", "adhesive", 7, "băng dán y tế, băng dính, băng vết thương", "adhesive bandage", "adhesive bandage bang dan y te dinh vet thuong"),
    em!("🥹", "admiration", 6, "buồn, chịu đựng, giận giữ, khóc, mặt kìm nén nước mắt, tự hào", "face holding back tears", "admiration aww back buon chiu dung gian giu khoc mat kim nen nuoc tu hao"),
    em!("🎫", "admission", 5, "vào cửa, vé", "ticket", "admission stub ticket vao cua ve"),
    em!("🎟", "admission_tickets", 5, "vé vào cửa", "admission tickets", "admission_tickets admission ticket tickets vao cua ve"),
    em!("🩷", "adorable", 7, "dễ thương, thích, trái tim màu hồng, yêu", "pink heart", "adorable 143 cute de thuong hong thich trai tim mau yeu"),
    em!("💞", "adorbs", 2, "đang quay, trái tim xoay vòng", "revolving hearts", "adorbs 143 anniversary dang quay trai tim xoay vong"),
    em!("🥰", "adore", 6, "mặt cười với 3 trái tim, phải lòng, yêu quý", "smiling face with hearts", "adore 3 crush mat cuoi voi trai tim phai long yeu quy"),
    em!("👴", "adult", 2, "cụ ông, đàn ông, đầu hói, già, người lớn", "old man", "adult bald elderly cu ong dan dau hoi gia nguoi lon"),
    em!("🚡", "aerial", 7, "cáp treo, đường xe điện, toa trần, trên không", "aerial tramway", "aerial cable car cap treo duong xe dien toa tran tren khong"),
    em!("🛬", "aeroplane", 7, "điểm đến, hạ cánh, máy bay đến nơi", "airplane arrival", "aeroplane airplane arrival den diem ha canh may bay noi"),
    em!("⚕", "aesculapius", 1, "biểu tượng y tế, cán bộ, rắn thần, y học", "medical symbol", "aesculapius medical medicine bieu tuong y te can bo ran than hoc"),
    em!("😨", "afraid", 1, "kinh hãi, mặt sợ hãi", "fearful face", "afraid anxious blame kinh hai mat so"),
    em!("🌍", "africa", 4, "châu âu, châu phi, địa cầu thể hiện châu âu-châu phi, thế giới, trái đất", "globe showing europe-africa", "africa earth europe chau au phi dia cau the hien au-chau gioi trai dat"),
    em!("🪮", "afro", 7, "chải, kiểu tóc afro, lược, pick", "hair pick", "afro comb groom chai kieu toc luoc pick"),
    em!("🔄", "again", 3, "làm mới, nút mũi tên ngược chiều kim đồng hồ, tua lại", "counterclockwise arrows button", "again anticlockwise arrow lam moi mui ten nguoc chieu kim dong nut ho tua lai"),
    em!("🔞", "age", 3, "cấm người dưới 18 tuổi, giới hạn độ tuổi, mười tám, vị thành niên", "no one under eighteen", "age 18 eighteen cam nguoi duoi tuoi gioi han do muoi tam vi thanh nien"),
    em!("🤝", "agreement", 6, "bắt tay, đồng ý, gặp mặt, rung", "handshake", "agreement deal hand bat tay dong y gap mat rung"),
    em!("🩼", "aid", 7, "đau, gậy chống, hỗ trợ di chuyển, khuyết tật, nạng", "crutch", "aid cane crutch dau gay chong ho tro di chuyen khuyet tat nang"),
    em!("🪟", "air", 7, "cửa sổ, không khí trong lành, khung, mở, trong suốt, xem", "window", "air frame fresh cua so khong khi trong lanh khung mo suot xem"),
    em!("✈", "airplane", 7, "di chuyển, máy bay, phi cơ, tàu bay", "airplane", "airplane aeroplane fly bay di chuyen may phi co tau"),
    em!("🛫", "airplane_departure", 7, "điểm khởi hành, làm thủ tục, máy bay khởi hành, tàu bay", "airplane departure", "airplane_departure aeroplane airplane check-in diem khoi hanh lam thu tuc may bay tau"),
    em!("🚨", "alarm", 7, "ánh sáng, đèn hiệu, đèn xe cảnh sát, quay vòng, xe hơi", "police car light", "alarm alert beacon anh sang canh sat den hieu xe quay vong hoi"),
    em!("⏰", "alarm_clock", 7, "đồng hồ báo thức, muộn, thời gian", "alarm clock", "alarm_clock alarm clock hours bao thuc dong ho muon thoi gian"),
    em!("🫎", "alces", 7, "động vật có vú, gạc, nai sừng tấm bắc mỹ, nai sừng xám", "moose", "alces animal antlers dong vat co vu gac nai sung tam bac my xam"),
    em!("🍻", "alcohol", 5, "chạm cốc bia, đồ uống, nước giải khát, quán ba", "clinking beer mugs", "alcohol bar beer bia cham coc do uong nuoc giai khat quan ba"),
    em!("⚗", "alembic", 1, "bình chưng cất, dụng cụ, hóa học", "alembic", "alembic chemistry tool binh chung cat dung cu hoa hoc"),
    em!("👾", "alien", 2, "đĩa bay, khuôn mặt, ngoài trái đất, người ngoài hành tinh, quái vật ngoài hành tinh, sinh vật", "alien monster", "alien creature extraterrestrial dia bay khuon mat ngoai trai dat nguoi hanh tinh quai vat sinh"),
    em!("👽", "alien2", 2, "đĩa bay, giả tưởng, khuôn mặt, ngoài trái đất, người ngoài hành tinh, sinh vật", "alien", "alien2 alien creature extraterrestrial dia bay gia tuong khuon mat ngoai trai dat nguoi hanh tinh sinh vat"),
    em!("📡", "aliens", 2, "ăng-ten vệ tinh, đĩa", "satellite antenna", "aliens antenna contact ang-ten ve tinh dia"),
    em!("◕", "all", 7, "hình tròn góc phần tư phía trên bên trái rỗng", "circle all but upper left quadrant filled", "all but circle hinh tron goc phan tu phia tren ben trai rong"),
    em!("🌰", "almond", 4, "hạt dẻ, thực vật", "chestnut", "almond chestnut plant hat de thuc vat"),
    em!("🦙", "alpaca", 6, "động vật, lạc đà alpaca, lạc đà guanaco, lạc đà không bướu, lạc đà vicuña, len", "llama", "alpaca animal guanaco dong vat lac da khong buou vicuña len"),
    em!("🦁", "alpha", 6, "cung hoàng đạo, cung sư tử, mặt sư tử", "lion", "alpha animal face cung hoang dao su tu mat"),
    em!("〽", "alternation", 7, "ký hiệu thay đổi luân phiên", "part alternation mark", "alternation mark part ky hieu thay doi luan phien"),
    em!("😳", "amazed", 1, "choáng váng, đỏ mặt, mặt đỏ ửng", "flushed face", "amazed awkward crazy choang vang do mat ung"),
    em!("🫢", "amazement", 7, "hoài nghi, kính nể, kinh ngạc, mặt với cặp mắt mở to và tay che miệng, ngạc nhiên, sợ hãi, xấu hổ", "face with open eyes and hand over mouth", "amazement awe disbelief hoai nghi kinh ne ngac mat voi cap mo to va tay che mieng nhien so hai xau ho"),
    em!("🚶", "amble", 7, "dáng đi, đang đi bộ, đi bộ leo núi, đi lang thang, đi thong dong, người đi bộ, tản bộ", "person walking", "amble gait hike dang di bo leo nui lang thang thong dong nguoi tan"),
    em!("🚑", "ambulance", 7, "xe cấp cứu, xe cộ, xe cứu thương", "ambulance", "ambulance emergency vehicle xe cap cuu co thuong"),
    em!("🏈", "american", 5, "bóng bầu dục mỹ, người mỹ, quả bóng", "american football", "american ball bowl bong bau duc my nguoi qua"),
    em!("🌎", "americas", 4, "châu mỹ, địa cầu, thế giới, thể hiện, trái đất", "globe showing americas", "americas earth globe chau my dia cau the gioi hien trai dat"),
    em!("🦠", "amoeba", 6, "amip, khoa học, vi khuẩn, vi rút, vi trùng", "microbe", "amoeba bacteria microbe amip khoa hoc vi khuan rut trung"),
    em!("🤏", "amount", 6, "ít, số lượng nhỏ, tay chụm", "pinching hand", "amount bit fingers it so luong nho tay chum"),
    em!("🏺", "amphora", 5, "bảo bình, hoàng đạo, nấu ăn, uống, vò hai quai", "amphora", "amphora aquarius cooking bao binh hoang dao nau an uong vo hai quai"),
    em!("🪬", "amulet", 7, "bùa hộ mệnh, fatima, hamsa, mary, miriam, sự bảo vệ, tay", "hamsa", "amulet fatima fortune bua ho menh hamsa mary miriam su bao ve tay"),
    em!("🎢", "amusement", 5, "con lăn, công viên giải trí, tàu lao dốc, tàu lượn siêu tốc", "roller coaster", "amusement coaster park con lan cong vien giai tri tau lao doc luon sieu toc"),
    em!("🫀", "anatomical", 7, "cơ quan tim, giải phẫu, khoa tim mạch, màu đỏ, nhịp tim, trái tim thật, trung tâm", "anatomical heart", "anatomical beat cardiology co quan tim giai phau khoa mach mau do nhip trai that trung tam"),
    em!("🔱", "anchor", 3, "biểu tượng đinh ba, công cụ, neo, tàu", "trident emblem", "anchor emblem poseidon bieu tuong dinh ba cong cu neo tau"),
    em!("⚓", "anchor2", 1, "dụng cụ, mỏ neo, tàu", "anchor", "anchor2 anchor ship tool dung cu mo neo tau"),
    em!("😇", "angel", 1, "giả tưởng, mặt cười có hào quang, ngây thơ, thiên thần", "smiling face with halo", "angel angelic angels gia tuong hao quang mat cuoi co ngay tho thien than"),
    em!("🪽", "angelic", 7, "bay lên, cánh, chim, hàng không, thần thoại, thiên đường, thiên thần", "wing", "angelic ascend aviation bay len canh chim hang khong than thoai thien duong"),
    em!("🗯", "anger", 3, "bong bóng góc phải, điên, khí cầu, tức giận", "right anger bubble", "anger angry balloon bong goc phai dien khi cau tuc gian"),
    em!("💢", "anger_symbol", 2, "biểu tượng giận giữ, điên, hài hước, tức giận", "anger symbol", "anger_symbol anger angry comic bieu tuong gian giu dien hai huoc tuc"),
    em!("📏", "angle", 2, "cạnh thẳng, thước kẻ, thước thẳng, toán", "straight ruler", "angle edge math canh thang thuoc ke toan"),
    em!("😠", "angry", 1, "điên, mặt giận giữ, tức giận", "angry face", "angry anger blame dien mat gian giu tuc"),
    em!("👿", "angry_face_with_horns", 2, "ma quỷ, mặt giận dữ có sừng, mặt giận giữ có sừng, tiểu yêu, tưởng tượng", "angry face with horns", "angry_face_with_horns angry demon devil ma quy mat gian du co sung giu tieu yeu tuong"),
    em!("😧", "anguished", 1, "mặt đau khổ", "anguished face", "anguished face forgot dau kho mat"),
    em!("🐏", "animal", 7, "cung bạch dương, cung hoàng đạo, cừu đực", "ram", "animal aries horns cung bach duong hoang dao cuu duc"),
    em!("🦶", "ankle", 6, "bàn chân, đá, dậm mạnh, mắt cá chân", "foot", "ankle feet foot ban chan da dam manh mat ca"),
    em!("💕", "anniversary", 2, "hai trái tim, hẹn hò, hôn, yêu", "two hearts", "anniversary 143 date hai trai tim hen ho hon yeu"),
    em!("😖", "annoyed", 1, "mặt xấu hổ", "confounded face", "annoyed confounded confused mat xau ho"),
    em!("🟰", "answer", 7, "dấu bằng đậm, toán", "heavy equals sign", "answer equal equality bang dau dam toan"),
    em!("🐜", "ant", 7, "côn trùng, động vật, kiến, vườn", "ant", "ant animal garden con trung dong vat kien vuon"),
    em!("📶", "antenna", 2, "ăng-ten, di động, điện thoại, vạch", "antenna bars", "antenna bar bars ang-ten di dong dien thoai vach"),
    em!("🫪", "anxiety", 7, "căng phồng, dễ tổn thương, hoảng loạn, lo lắng, ngạc nhiên, sốc", "distorted face", "anxiety bloated panic cang phong de ton thuong hoang loan lo lang ngac nhien soc"),
    em!("🫦", "anxious", 7, "cắn môi, hồi hộp, khó chịu, lo âu, lo lắng, sợ hãi, tán tỉnh", "biting lip", "anxious bite biting can moi hoi hop kho chiu lo au lang so hai tan tinh"),
    em!("😰", "anxious_face_with_sweat", 1, "lạnh, mặt lo lắng và toát mồ hôi mồ hôi, vội vã, xanh da trời", "anxious face with sweat", "anxious_face_with_sweat anxious blue cold lanh mat lo lang va toat mo hoi voi xanh da troi"),
    em!("🧟", "apocalypse", 6, "halloween, kinh dị, tận thế, xác chết sống lại, xác sống, zombie", "zombie", "apocalypse dead halloween kinh di tan the xac chet song lai zombie"),
    em!("🙇", "apology", 1, "cầu xin, cử chỉ, cúi người, hối tiếc, lấy làm tiếc, lời xin lỗi, người đang cúi đầu, tha thứ, tội nghiệp", "person bowing", "apology ask beg cau xin cu chi cui nguoi hoi tiec lay lam loi dang dau tha thu toi nghiep"),
    em!("🍎", "apple", 5, "đỏ, hoa quả, táo", "red apple", "apple diet food do hoa qua tao"),
    em!("🈸", "application", 7, "chữ tượng hình, nút tiếng nhật “đơn xin”", "japanese “application” button", "application button ideograph don xin chu tuong hinh nut tieng nhat"),
    em!("👮", "apprehend", 2, "bắt giữ, bị tóm, cảnh sát nằm vùng, công an, dừng xe, luật, sĩ quan", "police officer", "apprehend arrest citation bat giu bi tom canh sat nam vung cong an dung xe luat si quan"),
    em!("♒", "aquarius", 1, "bảo bình, cung hoàng đạo, lá số tử vi, người mang, nước", "aquarius", "aquarius bearer horoscope bao binh cung hoang dao la so tu vi nguoi mang nuoc"),
    em!("◟", "arc", 7, "cung tròn góc phần tư phía dưới bên trái", "lower left quadrant circular arc", "arc circular left cung tron goc phan tu phia duoi ben trai"),
    em!("🏹", "archer", 5, "cung hoàng đạo, cung tên, cung thủ, mũi tên, nhân mã", "bow and arrow", "archer archery arrow cung hoang dao ten thu mui nhan ma"),
    em!("🫓", "arepa", 7, "arepa, bánh mì dẹt, bánh mỳ cắt lát, lavash, pita, thực phẩm", "flatbread", "arepa bread flatbread banh mi det my cat lat lavash pita thuc pham"),
    em!("🫯", "argument", 7, "bất đồng quan điểm, cãi nhau, cãi vã, đánh nhau, náo loạn, tranh luận, vật lộn", "fight cloud", "argument brawl debate bat dong quan diem cai nhau va danh nao loan tranh luan vat lon"),
    em!("♈", "aries", 1, "chòm sao bạch dương, cung hoàng đạo, cừu đực, lá số tử vi", "aries", "aries horoscope ram bach duong chom sao cung hoang dao cuu duc la so tu vi"),
    em!("💪", "arm", 2, "bắp tay gập lại, cơ bắp, hài hước", "flexed biceps", "arm beast bench bap tay gap lai co hai huoc"),
    em!("🪖", "army", 7, "chiến binh, mũ bảo hiểm, mũ sắt quân đội, người lính, quân sự", "military helmet", "army helmet military chien binh mu bao hiem sat quan doi nguoi linh su"),
    em!("🛄", "arrived", 7, "nơi nhận hành lý", "baggage claim", "arrived baggage bags hanh ly nhan noi"),
    em!("🔙", "arrow", 3, "mũi tên back", "back arrow", "arrow back mui ten"),
    em!("🎨", "art", 5, "bảng màu, bảo tàng, nghệ thuật, vẽ", "artist palette", "art artist artsy bang mau bao tang nghe thuat ve"),
    em!("🚛", "articulated", 7, "di chuyển, lái xe, nối, ô tô, xe bán tải, xe cộ, xe tải", "articulated lorry", "articulated car drive di chuyen lai xe noi o to ban tai co"),
    em!("🥋", "arts", 6, "đồng phục võ thuật, judo, karate, taekwondo, thể thao", "martial arts uniform", "arts judo karate dong phuc vo thuat taekwondo the thao"),
    em!("⚱", "ashes", 1, "bình đựng di cốt, bình đựng tro cốt, cái chết, tang lễ", "funeral urn", "ashes death funeral binh dung di cot tro cai chet tang le"),
    em!("🌏", "asia", 4, "châu á, châu á-châu úc, châu úc, địa cầu, thế giới, thể hiện, trái đất", "globe showing asia-australia", "asia asia-australia australia chau a a-chau uc dia cau the gioi hien trai dat"),
    em!("🥷", "assassin", 6, "ẩn, chiến tranh, đấu sĩ, kẻ sát nhân, kỹ năng, người, ninja, tàng hình", "ninja", "assassin fight fighter an chien tranh dau si ke sat nhan ky nang nguoi ninja tang hinh"),
    em!("✳", "asterisk", 7, "dấu hoa thị tám cánh", "eight-spoked asterisk", "asterisk eight-spoked dau hoa thi tam canh"),
    em!("😮", "astonished", 1, "mặt có miệng há, mở, thông cảm", "face with open mouth", "astonished believe face forgot mat co mieng ha mo thong cam"),
    em!("😲", "astonished_face", 1, "hoàn toàn, mặt kinh ngạc, sốc", "astonished face", "astonished_face astonished cost face hoan toan kinh ngac mat soc"),
    em!("🌉", "at", 4, "cây cầu về đêm", "bridge at night", "at bridge night cau cay ve dem"),
    em!("⚛", "atheist", 1, "biểu tượng nguyên tử, người vô thần", "atom symbol", "atheist atom symbol bieu tuong nguyen tu nguoi vo than"),
    em!("⛹", "athletic", 1, "cầu thủ bóng rổ, ném sọt rổ, người chơi bóng, nhồi bóng, quả bóng, vận động viên, vô địch", "person bouncing ball", "athletic ball basketball bong ro cau thu nem sot nguoi choi nhoi qua van dong vien vo dich"),
    em!("🤾", "athletics", 6, "bắt bóng, lốp bóng, ném bóng, người chơi bóng ném, phát bóng, thể thao, vận động viên bóng ném", "person playing handball", "athletics ball catch bat bong nem lop nguoi choi phat the thao van dong vien"),
    em!("🏧", "atm", 5, "ký hiệu atm, máy rút tiền, ngân hàng, tự động", "atm sign", "atm automated bank ky hieu may rut tien ngan hang tu dong"),
    em!("🧲", "attraction", 6, "âm dương, chữ u, móng ngựa, nam châm, sức hút, từ tính", "magnet", "attraction horseshoe magnet am duong chu u mong ngua nam cham suc hut tu tinh"),
    em!("🍆", "aubergine", 5, "cà tím, rau, thực vật", "eggplant", "aubergine eggplant vegetable ca tim rau thuc vat"),
    em!("🛺", "auto", 7, "túc túc, tuk tuk, xe lam", "auto rickshaw", "auto rickshaw tuk tuc xe lam"),
    em!("🚘", "automobile", 7, "ô tô đang tới, xe hơi", "oncoming automobile", "automobile car cars dang toi o to xe hoi"),
    em!("🚗", "automobile2", 7, "ô tô, xe cộ", "automobile", "automobile2 automobile car driving o to xe co"),
    em!("🥮", "autumn", 6, "bánh trung thu, lễ hội, mặt trăng, mùa thu", "moon cake", "autumn cake festival banh trung thu le hoi mat trang mua"),
    em!("🛘", "avalanche", 7, "đá, động đất, lở đất, nguy hiểm, núi, thảm họa, tuyết lở", "landslide", "avalanche danger disaster da dong dat lo nguy hiem nui tham hoa tuyet"),
    em!("🥑", "avocado", 6, "hoa quả, quả bơ, thức ăn", "avocado", "avocado food fruit hoa qua bo thuc an"),
    em!("🎖", "award", 5, "huân chương quân đội, huy chương, lễ kỷ niệm, quân sự", "military medal", "award celebration medal huan chuong quan doi huy le ky niem su"),
    em!("💨", "away", 2, "chạy, chớp nhoáng, hài hước, lao đi", "dashing away", "away cloud comic chay chop nhoang hai huoc lao di"),
    em!("😃", "awesome", 1, "há to, mặt cười mắt mở to, miệng", "grinning face with big eyes", "awesome big eyes cuoi ha to mat mo mieng"),
    em!("😞", "awful", 1, "mặt thất vọng", "disappointed face", "awful blame dejected mat that vong"),
    em!("😬", "awk", 1, "mặt nhăn nhó", "grimacing face", "awk awkward dentist mat nhan nho"),
    em!("😐", "awkward", 1, "mặt ngây ra bất động, mặt trung lập", "neutral face", "awkward blank deadpan mat ngay ra bat dong trung lap"),
    em!("🪓", "ax", 7, "bổ đôi, chặt, chém, gỗ, rìu nhỏ", "axe", "ax axe chop bo doi chat chem go riu nho"),
    em!("🍼", "babies", 5, "bình, em bé, mới sinh, sữa, trẻ sơ sinh, uống", "baby bottle", "babies baby birth binh em be moi sinh sua tre so uong"),
    em!("🪆", "babooshka", 7, "babooshka, baboushka, babushka, búp bê lồng, búp bê matryoshka, lồng nhau, nước nga", "nesting dolls", "babooshka baboushka babushka bup be long matryoshka nhau nuoc nga"),
    em!("👶", "baby", 2, "trẻ con, trẻ em, trẻ sơ sinh", "baby", "baby babies children tre con em so sinh"),
    em!("👼", "baby_angel", 2, "bé con, mặt, thiên thần nhỏ, truyện cổ tích, tưởng tượng", "baby angel", "baby_angel angel baby church be con mat thien than nho truyen co tich tuong"),
    em!("🐤", "baby_chick", 7, "chim, gà con", "baby chick", "baby_chick animal baby bird chim ga con"),
    em!("🚼", "baby_symbol", 7, "biểu tượng trẻ em, thay đồ", "baby symbol", "baby_symbol baby changing symbol bieu tuong tre em thay do"),
    em!("🤚", "back", 6, "mu bàn tay giơ lên", "raised back of hand", "back backhand hand gio len mu ban tay"),
    em!("👇", "backhand", 7, "mu bàn tay, ngón tay, ngón trỏ trái chỉ xuống", "backhand index pointing down", "backhand down finger mu ban tay ngon tro trai chi xuong"),
    em!("👈", "backhand_index_pointing_left", 7, "mu bàn tay, ngón tay, ngón trỏ trái chỉ sang trái", "backhand index pointing left", "backhand_index_pointing_left backhand finger hand chi mu ban tay ngon tro trai sang"),
    em!("👉", "backhand_index_pointing_right", 7, "mu bàn tay, ngón tay, ngón trỏ trái chỉ sang phải", "backhand index pointing right", "backhand_index_pointing_right backhand finger hand chi mu ban tay ngon tro trai sang phai"),
    em!("👆", "backhand_index_pointing_up", 7, "ngón tay, ngón trỏ trái chỉ lên, tay trái", "backhand index pointing up", "backhand_index_pointing_up backhand finger hand chi len ngon tay tro trai"),
    em!("🎒", "backpack", 5, "ba lô đi học, cặp, trường, túi", "backpack", "backpack backpacking bag ba lo di hoc cap truong tui"),
    em!("🥾", "backpacking", 6, "cắm trại, đi bộ đường dài, du lịch bụi, giày leo núi, giày ống", "hiking boot", "backpacking boot brown cam trai di bo duong dai du lich bui giay leo nui ong"),
    em!("🥓", "bacon", 6, "thịt xông khói, thức ăn", "bacon", "bacon breakfast food thit xong khoi thuc an"),
    em!("🧫", "bacteria", 6, "đĩa petri, nhà sinh vật học, nuôi cấy, phòng thí nghiệm, vi khuẩn", "petri dish", "bacteria biologist biology dia petri nha sinh vat hoc nuoi cay phong thi nghiem vi khuan"),
    em!("🦹", "bad", 6, "độc ác, người, nhân vật phản diện, nhân vật siêu phản diện, siêu năng lực, tội phạm, xấu xa", "supervillain", "bad criminal evil ac doc nguoi nhan vat phan dien sieu nang luc toi pham xau xa"),
    em!("📛", "badge", 2, "tên, thẻ", "name badge", "badge name ten the"),
    em!("🦡", "badger", 6, "con lửng, động vật, lửng mật, quấy rầy", "badger", "badger animal honey con lung dong vat mat quay ray"),
    em!("🏸", "badminton", 5, "kỹ thuật ghi, trái cầu lông, trò chơi, vợt", "badminton", "badminton birdie game cau long ky thuat ghi trai tro choi vot"),
    em!("😚", "bae", 1, "hôn, mắt, mặt, nhắm", "kissing face with closed eyes", "bae 143 blush hon mat nham"),
    em!("🛍", "bag", 7, "khách sạn, túi mua sắm", "shopping bags", "bag bags hotel khach san mua sam tui"),
    em!("🥯", "bagel", 6, "bánh mỳ vòng, bánh vòng, bữa sáng, phết, tiệm bánh", "bagel", "bagel bakery bread banh my vong bua sang phet tiem"),
    em!("🛅", "baggage", 7, "hành lý bỏ quên, tủ khóa", "left luggage", "baggage case left hanh ly bo quen tu khoa"),
    em!("🫩", "bags", 7, "buồn ngủ, kiệt sức, mặt có túi mắt, mệt mỏi", "face with bags under eyes", "bags bored exhausted buon ngu kiet suc mat co tui met moi"),
    em!("🥖", "baguette", 6, "bánh mì que, bánh mỳ, pháp, thức ăn", "baguette bread", "baguette bread food banh mi que my phap thuc an"),
    em!("🪤", "bait", 7, "bẩy, bẫy chuột, mồi, pho mát", "mouse trap", "bait cheese lure bay chuot moi pho mat"),
    em!("🧁", "bakery", 6, "bánh ngọt, bánh nướng nhỏ, tiệm bánh, tráng miệng", "cupcake", "bakery cupcake dessert banh ngot nuong nho tiem trang mieng"),
    em!("♎", "balance", 1, "cân đối, công bằng, cung hoàng đạo, lá số tử vi, thiên bình", "libra", "balance horoscope justice can doi cong bang cung hoang dao la so tu vi thien binh"),
    em!("⚖", "balance_scale", 1, "cân thăng bằng, công lý, cung hoàng đạo, thiên bình", "balance scale", "balance_scale balance justice libra can thang bang cong ly cung hoang dao thien binh"),
    em!("🦲", "bald", 6, "cạo nhẵn, hóa trị, hói, không có tóc, trụi tóc", "bald", "bald chemotherapy hair cao nhan hoa tri hoi khong co toc trui"),
    em!("⚾", "ball", 1, "bóng chày, quả bóng, thể thao", "baseball", "ball baseball sport bong chay qua the thao"),
    em!("🥿", "ballet", 6, "giày bệt, giày búp bê, giày đi trong nhà, giày lười", "flat shoe", "ballet comfy flat giay bet bup be di trong nha luoi"),
    em!("🩰", "ballet_shoes", 7, "giày múa balê", "ballet shoes", "ballet_shoes ballet dance shoes bale giay mua"),
    em!("🎈", "balloon", 5, "bóng bay, lễ kỷ niệm, sinh nhật", "balloon", "balloon birthday celebrate bong bay le ky niem sinh nhat"),
    em!("🗳", "ballot", 3, "hòm phiếu với lá phiếu, thùng phiếu", "ballot box with ballot", "ballot box hom phieu voi la thung"),
    em!("🖊", "ballpoint", 3, "bút bi", "pen", "ballpoint pen but bi"),
    em!("🎍", "bamboo", 5, "cây tre, kiểu nhật bản, lễ kỷ niệm, trang trí cây thông", "pine decoration", "bamboo celebration decoration cay thong tre kieu nhat ban le ky niem trang tri"),
    em!("🍌", "banana", 5, "chuối, hoa quả, kali", "banana", "banana fruit potassium chuoi hoa qua kali"),
    em!("🪈", "band", 7, "âm nhạc, ban nhạc diễu hành, dàn nhạc giao hưởng, máy ghi âm, nhạc cụ hơi bằng gỗ, ống sáo, ống tiêu", "flute", "band fife flautist am nhac ban dieu hanh dan giao huong may ghi cu hoi bang go ong sao tieu"),
    em!("🤕", "bandage", 6, "đau, mặt đeo băng đầu, vết thương", "face with head-bandage", "bandage face head-bandage bang dau mat deo vet thuong"),
    em!("🧕", "bandana", 6, "hijab, khăn vuông, người phụ nữ quàng khăn trùm đầu, tichel", "woman with headscarf", "bandana head headscarf hijab khan trum dau vuong nguoi phu nu quang tichel"),
    em!("❕", "bang", 7, "cảm thán, dấu chấm than màu trắng, mờ", "white exclamation mark", "bang exclamation cam than cham dau mau trang mo"),
    em!("‼", "bangbang", 7, "chấm câu, hai dấu chấm than", "double exclamation mark", "bangbang cham cau than dau hai"),
    em!("🪕", "banjo", 7, "âm nhạc, có dây, đàn banjo", "banjo", "banjo music stringed am nhac co day dan"),
    em!("💶", "bank", 2, "hoá đơn, tiền giấy euro, tiền tệ", "euro banknote", "bank 100 banknote euro hoa don tien giay te"),
    em!("🏦", "bank2", 5, "ngân hàng, tòa nhà", "bank", "bank2 bank building ngan hang toa nha"),
    em!("🎋", "banner", 5, "biểu ngữ, cây tanabata, kiểu nhật bản, lễ kỷ niệm", "tanabata tree", "banner celebration japanese bieu ngu cay tanabata kieu nhat ban le ky niem"),
    em!("🧼", "bar", 6, "tắm, vệ sinh, xà phòng bánh, xát xà phòng", "soap", "bar bathing clean banh tam ve sinh xa phong xat"),
    em!("📊", "bar_chart", 2, "biểu đồ thanh, đồ thị", "bar chart", "bar_chart bar chart data bieu do thanh thi"),
    em!("🏋", "barbell", 5, "nâng tạ, người cử tạ, người nâng, tập luyện, tập thể dục, thanh tạ, thể hình, trọng lượng, vận động viên cử tạ", "person lifting weights", "barbell bodybuilder deadlift cu ta nang nguoi tap luyen the duc thanh hinh trong luong van dong vien"),
    em!("💇", "barber", 2, "làm đẹp, người được cắt tóc, phong cách, salon, thợ cắt tóc, tỉa tóc, tiệm cắt tóc, vẻ đẹp", "person getting haircut", "barber beauty chop cat toc lam dep nguoi duoc phong cach salon tho tia tiem ve"),
    em!("💈", "barber_pole", 2, "biển hiệu của thợ cắt tóc, cột", "barber pole", "barber_pole barber cut fresh bien hieu cua tho cat toc cot"),
    em!("🪾", "bare", 7, "cằn cỗi, cây chết, gỗ, hạn hán, mùa đông, nhánh cây, thân cây, trần, trụi lá", "leafless tree", "bare barren branches can coi cay chet go han mua dong nhanh than tran trui la"),
    em!("👣", "barefoot", 2, "các dấu chân, chân trần, in dấu, quần áo", "footprints", "barefoot clothing footprint cac dau chan tran in quan ao"),
    em!("🤮", "barf", 6, "mặt nôn mửa, ốm", "face vomiting", "barf ew face mat non mua om"),
    em!("🉐", "bargain", 7, "chữ tượng hình, nút tiếng nhật “mặc cả”", "japanese “bargain” button", "bargain button ideograph mac ca chu tuong hinh nut tieng nhat"),
    em!("🍯", "barrel", 5, "hũ mật ong, ngọt", "honey pot", "barrel bear food hu mat ong ngot"),
    em!("🚧", "barrier", 7, "công trường, rào chắn", "construction", "barrier construction cong truong rao chan"),
    em!("🧢", "baseball", 6, "mũ bóng chày, mũ lưỡi trai", "billed cap", "baseball bent billed mu bong chay luoi trai"),
    em!("🧺", "basket", 6, "cái giỏ, dã ngoại, giặt ủi, trồng trọt", "basket", "basket farming laundry cai gio da ngoai giat ui trong trot"),
    em!("🏀", "basketball", 5, "bóng rổ, quả bóng, thể thao, vòng", "basketball", "basketball ball hoop bong ro qua the thao vong"),
    em!("🦇", "bat", 6, "dơi, động vật, ma cà rồng", "bat", "bat animal vampire doi dong vat ma ca rong"),
    em!("🛁", "bath", 7, "bồn tắm", "bathtub", "bath bathtub bon tam"),
    em!("👙", "bathing", 2, "áo tắm hai mảnh, bể bơi, quần áo", "bikini", "bathing beach bikini ao tam hai manh be boi quan"),
    em!("🪥", "bathroom", 7, "bàn chải răng, nha khoa, phòng tắm, sạch sẽ, vệ sinh", "toothbrush", "bathroom brush clean ban chai rang nha khoa phong tam sach se ve sinh"),
    em!("🔋", "battery", 3, "pin", "battery", "battery pin"),
    em!("😭", "bawling", 1, "buồn, mặt khóc to, nước mắt, thổn thức", "loudly crying face", "bawling cry crying buon khoc mat to nuoc thon thuc"),
    em!("🎂", "bday", 5, "bánh sinh nhật, lễ kỷ niệm, món tráng miệng, ngọt", "birthday cake", "bday birthday cake banh sinh nhat le ky niem mon trang mieng ngot"),
    em!("🌞", "beach", 4, "bãi biển, mặt trời có hình mặt người, sáng, thời tiết", "sun with face", "beach bright day bai bien mat troi co hinh nguoi sang thoi tiet"),
    em!("🏖", "beach_with_umbrella", 5, "bãi biển với chiếc ô", "beach with umbrella", "beach_with_umbrella beach umbrella bai bien voi chiec o"),
    em!("🛙", "beacon", 7, "ánh sáng, đèn biển, điều hướng, giác ngộ, hàng hải, hướng dẫn, hy vọng, tín hiệu", "lighthouse", "beacon enlightenment guidance anh sang bien den dieu huong giac ngo hang hai dan hy vong tin hieu"),
    em!("📿", "beads", 2, "lời cầu nguyện, quần áo, tôn giáo, tràng hạt, vòng cổ", "prayer beads", "beads clothing necklace hat loi cau nguyen quan ao ton giao trang vong co"),
    em!("😁", "beaming", 1, "cười nhe răng và mắt cười, mặt", "beaming face with smiling eyes", "beaming eye eyes cuoi nhe rang va mat"),
    em!("🫛", "beans", 7, "đậu hà lan, đậu nành, quả đậu, rau, vỏ", "pea pod", "beans beanstalk edamame dau ha lan nanh qua rau vo"),
    em!("🫘", "beans2", 7, "cây họ đậu, hạt đậu, thận, thức ăn", "beans", "beans2 beans food kidney cay ho dau hat than thuc an"),
    em!("🐻", "bear", 7, "động vật, gầm, gấu xám, mặt, mật ong", "bear", "bear animal face dong vat gam gau xam mat ong"),
    em!("🧔", "beard", 6, "người đàn ông có râu", "person: beard", "beard bearded person nguoi dan ong co rau"),
    em!("⛎", "bearer", 1, "con rắn, cung hoàng đạo, người mang, xà phu", "ophiuchus", "bearer ophiuchus serpent con ran cung hoang dao nguoi mang xa phu"),
    em!("🪘", "beat", 7, "conga, đập, nhạc cụ, nhịp, trống dài", "long drum", "beat conga drum dap nhac cu nhip trong dai"),
    em!("💓", "beating", 2, "dao động, nhịp tim, trái tim đang đập", "beating heart", "beating 143 cardio dao dong dap nhip tim trai dang"),
    em!("🪷", "beauty", 7, "ấn độ giáo, hoa sen, phật giáo, sự tinh khiết, việt nam", "lotus", "beauty buddhism calm an do giao hoa sen phat su tinh khiet viet nam"),
    em!("🦫", "beaver", 6, "động vật, hải ly, răng, xây đập", "beaver", "beaver animal dam dong vat hai ly rang xay dap"),
    em!("🫴", "beckon", 7, "bàn tay có lòng bàn tay hướng lên, bắt, đến, mời gọi, vẫy gọi", "palm up hand", "beckon catch come ban tay co long huong len bat den moi goi vay"),
    em!("😴", "bed", 1, "không quan tâm, mặt đang ngủ, mệt mỏi, ngủ ngoan, sao cũng được, zzz", "sleeping face", "bed bedtime face khong quan tam mat dang ngu met moi ngoan sao cung duoc zzz"),
    em!("🛏", "bed2", 7, "giường, khách sạn, ngủ", "bed", "bed2 bed hotel sleep giuong khach san ngu"),
    em!("🥱", "bedtime", 6, "buồn ngủ, chán, không quan tâm, mặt đang ngáp, mặt ngáp, mệt mỏi, ngủ thôi, sao cũng được", "yawning face", "bedtime bored face buon ngu chan khong quan tam mat dang ngap met moi thoi sao cung duoc"),
    em!("🍺", "beer", 5, "bia, cốc, đồ uống, quán bar", "beer mug", "beer alcohol ale bar bia coc do uong quan"),
    em!("🫜", "beet", 7, "củ cải đường, rau, rễ, vườn", "root vegetable", "beet food garden cu cai duong rau re vuon"),
    em!("🪲", "beetle", 7, "bọ cánh cứng, côn trùng, động vật", "beetle", "beetle animal bug bo canh cung con trung dong vat"),
    em!("😕", "befuddled", 1, "mặt bối rối", "confused face", "befuddled confused confusing boi roi mat"),
    em!("🥺", "begging", 6, "lòng thương, mặt cầu xin, mắt cún con, xin xỏ", "pleading face", "begging big eyes long thuong mat cau xin cun con xo"),
    em!("🔰", "beginner", 3, "hình v, ký hiệu của nhật cho người mới bắt đầu, lá", "japanese symbol for beginner", "beginner chevron green hinh v ky hieu cua nhat cho nguoi moi bat dau la"),
    em!("⛅", "behind", 1, "mặt trời sau đám mây", "sun behind cloud", "behind cloud cloudy mat troi sau dam may"),
    em!("🛎", "bell", 7, "chuông gọi phục vụ, khách sạn", "bellhop bell", "bell bellhop hotel chuong goi phuc vu khach san"),
    em!("🔔", "bell2", 3, "cái chuông, giờ nghỉ, nhà thờ", "bell", "bell2 bell break church cai chuong gio nghi nha tho"),
    em!("🫑", "bell_pepper", 7, "ớt chuông, rau, thức ăn", "bell pepper", "bell_pepper bell capsicum food ot chuong rau thuc an"),
    em!("🔕", "bell_with_slash", 3, "cấm, chuông với dấu gạch chéo, im lặng, tắt tiếng", "bell with slash", "bell_with_slash bell forbidden mute cam chuong voi dau gach cheo im lang tat tieng"),
    em!("🫃", "belly", 7, "bụng bầu, căng phồng, có thai, người đàn ông mang bầu, no đủ", "pregnant man", "belly bloated full bung bau cang phong co thai nguoi dan ong mang no du"),
    em!("♭", "bemolle", 1, "âm nhạc, giáng, nốt", "flat", "bemolle flat music am nhac giang not"),
    em!("🦵", "bent", 6, "chân tay, đá, gập chân", "leg", "bent foot kick chan tay da gap"),
    em!("🍱", "bento", 5, "hộp cơm bento", "bento box", "bento box food com hop"),
    em!("🫐", "berries", 7, "hoa quả, màu xanh, quả mọng, quả việt quất, thực phẩm", "blueberries", "berries berry bilberry hoa qua mau xanh mong viet quat thuc pham"),
    em!("🍓", "berry", 5, "dâu tây, quả mọng, trái cây", "strawberry", "berry fruit strawberry dau tay qua mong trai cay"),
    em!("💜", "bestest", 2, "trái tim tím", "purple heart", "bestest 143 emotion tim trai"),
    em!("👯", "bestie", 2, "bản sao, bạn tâm giao, bạn thân, bộ đôi, những người đeo tai thỏ, phụ nữ đeo tai thỏ, sinh đôi, tiệc tùng, vũ công", "people with bunny ears", "bestie bff bunny ban sao tam giao than bo doi nhung nguoi deo tai tho phu nu sinh tiec tung vu cong"),
    em!("🧃", "beverage", 6, "đồ uống, hộp, ngọt, nước ép, ống hút", "beverage box", "beverage box juice do uong hop ngot nuoc ep ong hut"),
    em!("👥", "bff", 2, "các bóng tượng bán thân", "busts in silhouette", "bff bust busts bong cac tuong ban than"),
    em!("🚳", "bicycle", 7, "bị cấm, bị nghiêm cấm, cấm xe đạp, không", "no bicycles", "bicycle bicycles bike bi cam nghiem xe dap khong"),
    em!("🚲", "bicycle2", 7, "xe cộ, xe đạp", "bicycle", "bicycle2 bicycle bike class xe co dap"),
    em!("🫈", "bigfoot", 7, "chân to, khổng lồ, người rừng, người tuyết, nhiều lông, sinh vật bí ẩn, yeti", "hairy creature", "bigfoot cryptid forest chan to khong lo nguoi rung tuyet nhieu long sinh vat bi an yeti"),
    em!("🔐", "bike", 3, "bảo mật, đóng, khóa với chìa", "locked with key", "bike closed key bao mat chia dong khoa voi"),
    em!("💲", "billion", 2, "ký hiệu đô la đậm, tiền tệ", "heavy dollar sign", "billion cash charge do la ky hieu dam tien te"),
    em!("🚤", "billionaire", 7, "thuyền, xuồng cao tốc", "speedboat", "billionaire boat lake thuyen xuong cao toc"),
    em!("🚮", "bin", 7, "ký hiệu bỏ rác vào thùng, thùng rác, xả rác", "litter in bin sign", "bin litter litterbin ky hieu bo rac vao thung xa"),
    em!("☣", "biohazard", 1, "ký hiệu, nguy hiểm sinh học", "biohazard", "biohazard sign ky hieu nguy hiem sinh hoc"),
    em!("🧬", "biologist", 6, "adn, di truyền, gien, nhà sinh vật học, sự sống, tiến hóa", "dna", "biologist dna evolution adn di truyen gien nha sinh vat hoc su song tien hoa"),
    em!("🐦", "bird", 7, "chim, động vật", "bird", "bird animal ornithology chim dong vat"),
    em!("🎁", "birthday", 5, "gói quà, hộp, lễ kỷ niệm, quà tặng", "wrapped gift", "birthday bow box goi qua hop le ky niem tang"),
    em!("🦬", "bison", 6, "bò rừng, đàn, động vật, trâu", "bison", "bison animal buffalo bo rung dan dong vat trau"),
    em!("🦟", "bite", 6, "bệnh, con muỗi, côn trùng, đốt, sốt rét, vi rút", "mosquito", "bite disease fever benh con muoi trung dot sot ret vi rut"),
    em!("🔲", "black", 3, "hình học, nút hình vuông màu đen", "black square button", "black button geometric hinh hoc vuong nut mau den"),
    em!("⚫", "black_circle", 1, "hình học, hình tròn màu đen", "black circle", "black_circle black circle geometric hinh hoc tron mau den"),
    em!("🏴", "black_flag", 5, "cờ đen, vẫy", "black flag", "black_flag black flag waving co den vay"),
    em!("🖤", "black_heart", 3, "điều ác, tim đen, xấu", "black heart", "black_heart black evil heart den dieu ac tim xau"),
    em!("⬛", "black_large_square", 3, "hình học, hình vuông lớn màu đen", "black large square", "black_large_square black geometric large hinh hoc vuong lon mau den"),
    em!("◾", "black_medium_small_square", 7, "hình học, hình vuông nhỏ vừa màu đen", "black medium-small square", "black_medium_small_square black geometric medium-small hinh hoc vuong nho vua mau den"),
    em!("◼", "black_medium_square", 7, "hình học, hình vuông trung bình màu đen", "black medium square", "black_medium_square black geometric medium hinh hoc vuong trung binh mau den"),
    em!("✒", "black_nib", 7, "bút mực, ngòi bút đen", "black nib", "black_nib black nib pen but muc ngoi den"),
    em!("▪", "black_small_square", 7, "hình học, hình màu đen, hình vuông màu đen, hình vuông nhỏ màu đen", "black small square", "black_small_square black geometric small hinh hoc mau den vuong nho"),
    em!("🛼", "blades", 7, "con lăn, giày trượt patin, thể thao", "roller skate", "blades roller skate con lan giay truot patin the thao"),
    em!("🩸", "bleed", 7, "chấn thương, chu kỳ kinh nguyệt, giọt máu, hiến máu, thuốc, y tế", "drop of blood", "bleed blood donation chan thuong chu ky kinh nguyet giot mau hien thuoc y te"),
    em!("⛪", "bless", 1, "cầu nguyện, cây thánh giá, đạo cơ đốc, nhà thờ, tôn giáo", "church", "bless chapel christian cau nguyen cay thanh gia dao co doc nha tho ton giao"),
    em!("🫷", "block", 7, "bàn tay đẩy sang trái, chặn, chờ, đập tay, dừng lại, thôi, từ chối", "leftwards pushing hand", "block five halt ban tay day sang trai chan cho dap dung lai thoi tu choi"),
    em!("👱", "blond", 2, "người tóc vàng hoe", "person: blond hair", "blond blond-haired human nguoi toc vang hoe"),
    em!("🧛", "blood", 6, "bất tử, đáng sợ, dracula, halloween, hóa trang, ma cà rồng, máu, răng nanh, siêu nhiên, xác sống", "vampire", "blood dracula fangs bat tu dang so halloween hoa trang ma ca rong mau rang nanh sieu nhien xac song"),
    em!("🪻", "bloom", 7, "bluebonnet, bụi hoa, cây, đậu lupin, hoa dạ lan hương, hoa len mũ xanh, hoa mõm sói, hoa oải hương, hoa tiên ông, hoa tử đinh hương, lục bình, màu chàm, mùa xuân, tím", "hyacinth", "bloom bluebonnet flower bui hoa cay dau lupin da lan huong len mu xanh mom soi oai tien ong tu dinh luc binh mau cham mua xuan tim"),
    em!("🌼", "blossom", 4, "bồ công anh, hoa, thực vật", "blossom", "blossom buttercup dandelion bo cong anh hoa thuc vat"),
    em!("👚", "blouse", 2, "quần áo nữ", "woman’s clothes", "blouse clothes clothing nu quan ao"),
    em!("🌬", "blow", 4, "đám mây, khuôn mặt gió, thổi", "wind face", "blow cloud face dam may gio khuon mat thoi"),
    em!("🐡", "blowfish", 7, "cá bơn, cá nóc, động vật", "blowfish", "blowfish animal fish ca bon noc dong vat"),
    em!("🤯", "blown", 6, "bị sốc, đầu nổ tung", "exploding head", "blown explode exploding bi soc dau no tung"),
    em!("🩵", "blue", 7, "143, cảm xúc, đặc biệt, dễ thương, thích, trái tim màu xanh dương nhạt, xanh lơ, xanh mòng két, yêu", "light blue heart", "blue 143 cute cam xuc dac biet de thuong thich trai tim mau xanh duong nhat lo mong ket yeu"),
    em!("📘", "blue_book", 2, "sách màu lam, xanh lam", "blue book", "blue_book blue book education sach mau lam xanh"),
    em!("🔵", "blue_circle", 3, "hình học, hình tròn màu lam", "blue circle", "blue_circle blue circle geometric hinh hoc tron mau lam"),
    em!("💙", "blue_heart", 2, "trái tim màu lam", "blue heart", "blue_heart 143 blue emotion mau lam trai tim"),
    em!("🟦", "blue_square", 7, "hình vuông màu xanh da trời, màu lam, ô vuông", "blue square", "blue_square blue square hinh vuong mau xanh da troi lam o"),
    em!("📀", "bluray", 2, "chuẩn đĩa quang, dvd, máy tính", "dvd", "bluray blu-ray cd computer chuan dia quang dvd may tinh"),
    em!("😊", "blush", 1, "cười mỉm, đỏ mặt, hài lòng, mặt tươi cười với đôi mắt biết cười, mỉm cười, vui mừng", "smiling face with smiling eyes", "blush eye eyes cuoi mim do mat hai long tuoi voi doi biet vui mung"),
    em!("🐗", "boar", 7, "động vật, lợn rừng", "boar", "boar animal pig dong vat lon rung"),
    em!("🛹", "board", 7, "ván trượt", "skateboard", "board skate skateboard van truot"),
    em!("🛶", "boat", 7, "thuyền, xuồng", "canoe", "boat canoe thuyen xuong"),
    em!("🧋", "boba", 6, "bong bóng, ngọc trai, sữa, trà, trân châu", "bubble tea", "boba bubble food bong ngoc trai sua tra tran chau trasua"),
    em!("👁", "body", 7, "cơ thể, một mắt", "eye", "body 1 eye co the mat mot"),
    em!("🥬", "bok", 6, "cải bắp, cải thìa, cải xoăn, rau diếp, salat, xanh lá", "leafy green", "bok burgers cabbage cai bap thia xoan rau diep salat xanh la"),
    em!("🎥", "bollywood", 5, "bollywood, hollywood, máy quay phim, rạp chiếu phim", "movie camera", "bollywood camera cinema hollywood may quay phim rap chieu"),
    em!("🔩", "bolt", 3, "đai ốc và bu lông, dụng cụ", "nut and bolt", "bolt home improvement bu long dai oc va dung cu"),
    em!("💥", "bomb", 2, "bom, bùng nổ, hài hước, va chạm", "collision", "bomb boom collide bom bung no hai huoc va cham"),
    em!("💣", "bomb2", 2, "bom, hài hước, nguy hiểm, nổ", "bomb", "bomb2 bomb boom comic bom hai huoc nguy hiem no"),
    em!("🦴", "bone", 6, "bộ xương, chó, xương đòn", "bone", "bone bones dog bo xuong cho don"),
    em!("🩻", "bones", 7, "bác sĩ, bộ xương, x-quang, y tế", "x-ray", "bones doctor medical bac si bo xuong x-quang y te"),
    em!("👻", "boo", 2, "ma, mặt, quái vật, sinh vật, truyện cổ tích, tưởng tượng", "ghost", "boo creature excited ma mat quai vat sinh truyen co tich tuong"),
    em!("📚", "book", 2, "đọc, học tập, sách, thư viện, tri thức, trường học", "books", "book books education doc hoc tap sach thu vien tri thuc truong"),
    em!("🔖", "bookmark", 3, "đánh dấu trang", "bookmark", "bookmark mark danh dau trang"),
    em!("📑", "bookmark_tabs", 2, "đánh dấu, tab dấu trang", "bookmark tabs", "bookmark_tabs bookmark mark marker danh dau trang tab"),
    em!("🎆", "boom", 5, "giải trí, lễ kỷ niệm, pháo hoa", "fireworks", "boom celebration entertainment giai tri le ky niem phao hoa"),
    em!("🪃", "boomerang", 7, "australia, bật lại, boomerang, bumơrang, dội lại, thổ dân, vũ khí", "boomerang", "boomerang rebound repercussion australia bat lai bumorang doi tho dan vu khi"),
    em!("👢", "boot", 2, "giày bốt nữ, phụ nữ, quần áo", "woman’s boot", "boot clothes clothing bot giay nu phu quan ao"),
    em!("😒", "bored", 1, "buồn, không vui, mặt", "unamused face", "bored face buon khong vui mat"),
    em!("😏", "boss", 1, "mặt cười khẩy", "smirking face", "boss dapper face cuoi khay mat"),
    em!("🧴", "bottle", 6, "chai sữa dưỡng da, dầu gội, kem chống nắng, kem dưỡng ẩm", "lotion bottle", "bottle lotion moisturizer chai sua duong da dau goi kem chong nang am"),
    em!("🍾", "bottle_with_popping_cork", 5, "chai rượu với nút gỗ bật ra, đồ uống, quán bar", "bottle with popping cork", "bottle_with_popping_cork bar bottle cork bat ra chai ruou voi nut go do uong quan"),
    em!("🪨", "boulder", 7, "hòn đá, nặng, rắn, tảng đá", "rock", "boulder heavy rock da hon nang ran tang"),
    em!("💐", "bouquet", 2, "bó hoa, cây, hẹn hò, kỷ niệm, lãng mạn, sinh nhật, tình yêu", "bouquet", "bouquet anniversary birthday bo hoa cay hen ho ky niem lang man sinh nhat tinh yeu"),
    em!("🥣", "bowl", 6, "bát, bữa sáng, cháo, ngũ cốc, thìa, yến mạch", "bowl with spoon", "bowl breakfast cereal bat bua sang chao ngu coc thia yen mach"),
    em!("🎳", "bowling", 5, "bowling, quả bóng, trò chơi", "bowling", "bowling ball game qua bong tro choi"),
    em!("🗃", "box", 3, "hộp đựng hồ sơ, tệp, thẻ", "card file box", "box card file hop dung ho so tep the"),
    em!("🥊", "boxing", 6, "găng tay quyền anh", "boxing glove", "boxing glove gang tay quyen anh"),
    em!("👦", "boy", 2, "cậu bé, con trai", "boy", "boy bright-eyed child cau be con trai"),
    em!("🦕", "brachiosaurus", 6, "khủng long chân thằn lằn, khủng long to ăn cây cối, thằn lằn hai óc, uyển long", "sauropod", "brachiosaurus brontosaurus dinosaur khung long chan than lan to an cay coi hai oc uyen"),
    em!("🧠", "brain", 6, "não, thông minh", "brain", "brain intelligent smart nao thong minh"),
    em!("🤓", "brainy", 6, "bốn mắt, chuyên gia, đam mê, mặt mọt sách, thông minh", "nerd face", "brainy clever expert bon mat chuyen gia dam me mot sach thong minh"),
    em!("🪹", "branch", 7, "làm tổ, tổ trống rỗng", "empty nest", "branch empty home lam to trong rong"),
    em!("🪊", "brass", 7, "âm nhạc, buồn, đồng, jazz, nhạc cụ, trượt", "trombone", "brass instrument jazz am nhac buon dong cu truot"),
    em!("🥐", "bread", 6, "bánh móng ngựa, bánh mỳ, bánh sừng bò, pháp, thức ăn", "croissant", "bread breakfast crescent banh mong ngua my sung bo phap thuc an"),
    em!("🍞", "bread2", 5, "bánh mì nướng, lúa mì, ngũ cốc, nhà hàng, ổ bánh mì, thực phẩm, tinh bột", "bread", "bread2 bread carbs food banh mi nuong lua ngu coc nha hang o thuc pham tinh bot"),
    em!("💔", "break", 2, "bị vỡ, buồn, cô đơn, trái tim tan vỡ", "broken heart", "break broken crushed bi vo buon co don trai tim tan"),
    em!("🍴", "breakfast", 5, "ăn sáng, bữa sáng, bữa tối, bữa trưa, cho ăn, dao, dĩa, đồ ăn, đói, nấu ăn, ngon miệng, nhà hàng", "fork and knife", "breakfast breaky cooking an sang bua toi trua cho dao dia do doi nau ngon mieng nha hang"),
    em!("🫫", "breaking", 7, "sự căng thẳng, sự che giấu, sự chuyển hoá, sự hé lộ, sự kiên cường, sự sụp đổ, sự tan vỡ", "cracking face", "breaking crumbling masking su cang thang che giau chuyen hoa he lo kien cuong sup do tan vo"),
    em!("🤱", "breast_feeding", 6, "cho bú, cho con bú, em bé, nuôi con bằng sữa mẹ, vú", "breast-feeding", "breast_feeding baby breast breast-feeding cho bu con em be nuoi bang sua me vu"),
    em!("🫁", "breath", 7, "cơ quan, hít vào, hô hấp, hơi thở, phổi, thở ra", "lungs", "breath breathe exhalation co quan hit vao ho hap hoi tho phoi ra"),
    em!("🫖", "brew", 7, "ấm trà, đồ uống, thực phẩm, ủ", "teapot", "brew drink food am tra do uong thuc pham u"),
    em!("🧱", "brick", 6, "đất sét, gạch, tường, vữa", "brick", "brick bricks clay dat set gach tuong vua"),
    em!("💼", "briefcase", 2, "cặp tài liệu, văn phòng", "briefcase", "briefcase office cap tai lieu van phong"),
    em!("🩲", "briefs", 7, "bộ đồ bơi, bộ đồ tắm, một mảnh, quần lót", "briefs", "briefs bathing one-piece bo do boi tam mot manh quan lot"),
    em!("🔆", "bright", 3, "độ sáng, nút sáng", "bright button", "bright brightness button do sang nut"),
    em!("👧", "brighteyed", 2, "bím tóc, cô gái, con gái, cung hoàng đạo, trẻ, xử nữ", "girl", "brighteyed bright-eyed child daughter bim toc co gai con cung hoang dao tre xu nu"),
    em!("🔅", "brightness", 3, "độ sáng, nút mờ, thấp", "dim button", "brightness button dim do sang mo nut thap"),
    em!("🫝", "brine", 7, "dưa chuột bao tử, gia vị, lên men, nước muối, rắc rối, tương ớt ngọt", "pickle", "brine condiment cucumber dua chuot bao tu gia vi len men nuoc muoi rac roi tuong ot ngot"),
    em!("🛜", "broadband", 7, "băng thông rộng, bộ định tuyến, điện thoại thông minh, hotspot, internet, kết nối, không dây, mạng lan, máy tính, wifi", "wireless", "broadband computer connectivity bang thong rong bo dinh tuyen dien thoai minh hotspot internet ket noi khong day mang lan may tinh wifi"),
    em!("🥦", "broccoli", 6, "bông cải xanh, cải bắp dại, hoa lơ, xúp lơ xanh", "broccoli", "broccoli cabbage wild bong cai xanh bap dai hoa lo xup"),
    em!("🧹", "broom", 6, "cây chổi, làm sạch, phù thủy, quét dọn", "broom", "broom cleaning sweeping cay choi lam sach phu thuy quet don"),
    em!("🤎", "brown", 6, "trái tim màu nâu", "brown heart", "brown 143 heart mau nau trai tim"),
    em!("🟤", "brown_circle", 7, "hình tròn màu nâu, vòng tròn", "brown circle", "brown_circle brown circle hinh tron mau nau vong"),
    em!("🟫", "brown_square", 7, "hình vuông màu nâu, ô vuông", "brown square", "brown_square brown square hinh vuong mau nau o"),
    em!("🧥", "brr", 6, "áo choàng, áo khoác, lạnh", "coat", "brr bundle coat ao choang khoac lanh"),
    em!("💩", "bs", 2, "chất thải, đống phân, hài hước, khuôn mặt, quái vật", "pile of poo", "bs comic doo chat thai dong phan hai huoc khuon mat quai vat"),
    em!("🫧", "bubble", 7, "bong bóng, dưới nước, ợ hơi, sạch sẽ, xà phòng", "bubbles", "bubble bubbles burp bong duoi nuoc o hoi sach se xa phong"),
    em!("🪣", "bucket", 7, "thùng to, xô", "bucket", "bucket cask pail thung to xo"),
    em!("💂", "buckingham", 2, "bảo vệ, cung điện buckingham, london, mũ bảo hiểm", "guard", "buckingham guard helmet bao ve cung dien london mu hiem"),
    em!("☸", "buddhist", 1, "bánh xe, đạo phật, pháp luân, phật giáo, tôn giáo", "wheel of dharma", "buddhist dharma religion banh xe dao phat phap luan giao ton"),
    em!("🐛", "bug", 7, "bọ, côn trùng, động vật, vườn", "bug", "bug animal garden bo con trung dong vat vuon"),
    em!("👷", "build", 2, "công nhân xây dựng, mũ bảo hiểm, sửa chữa, tu sửa", "construction worker", "build construction fix cong nhan xay dung mu bao hiem sua chua tu"),
    em!("🏪", "building", 5, "cửa hàng tiện lợi", "convenience store", "building 24 convenience cua hang tien loi"),
    em!("🏗", "building_construction", 5, "cần cẩu, công trường xây dựng", "building construction", "building_construction building construction crane can cau cong truong xay dung"),
    em!("💡", "bulb", 2, "ánh sáng, bóng đèn, điện, hài hước, ý tưởng", "light bulb", "bulb comic electric anh sang bong den dien hai huoc y tuong idea"),
    em!("🎯", "bull", 5, "hồng tâm, mục tiêu, phi tiêu, trò chơi, trúng đích", "bullseye", "bull bullseye dart hong tam muc tieu phi tro choi trung dich"),
    em!("🚅", "bullet", 7, "đường sắt, tàu cao tốc nhật bản, tàu hỏa, tàu viên đạn, tốc độ", "bullet train", "bullet high-speed nose duong sat tau cao toc nhat ban hoa vien dan do"),
    em!("🧣", "bundle", 6, "cổ, khăn quàng, lạnh, ủ ấm", "scarf", "bundle cold neck co khan quang lanh u am"),
    em!("🛟", "buoy", 7, "an toàn, cấp cứu, phao cứu sinh, phao nổi, phương tiện cứu hộ", "ring buoy", "buoy float life an toan cap cuu ho phao sinh noi phuong tien"),
    em!("🍔", "burger", 5, "bánh hamburger, bánh kẹp", "hamburger", "burger eat fast banh hamburger kep"),
    em!("🌯", "burrito", 4, "bánh burrito, bánh mexico", "burrito", "burrito mexican wrap banh mexico"),
    em!("🪏", "bury", 7, "đào, lỗ, thuổng, xẻng, xúc", "shovel", "bury dig garden dao lo thuong xeng xuc"),
    em!("🚏", "bus", 7, "điểm dừng xe buýt, dừng lại", "bus stop", "bus busstop stop diem dung xe buyt lai"),
    em!("🚌", "bus2", 7, "trường học, xe buýt, xe cộ", "bus", "bus2 bus school vehicle truong hoc xe buyt co"),
    em!("🈺", "business", 7, "chữ tượng hình, nút tiếng nhật “mở cửa kinh doanh”", "japanese “open for business” button", "business button ideograph mo cua kinh doanh chu tuong hinh nut tieng nhat"),
    em!("👤", "bust", 2, "bóng tượng bán thân", "bust in silhouette", "bust mysterious shadow bong tuong ban than"),
    em!("🧈", "butter", 6, "bơ sữa", "butter", "butter dairy bo sua"),
    em!("🦋", "butterfly", 6, "bướm, côn trùng, đẹp", "butterfly", "butterfly insect pretty buom con trung dep"),
    em!("🆑", "button", 7, "nút cl", "cl button", "button cl nut"),
    em!("🍊", "c", 5, "hoa quả, quả cam, quýt", "tangerine", "c citrus fruit hoa qua cam quyt"),
    em!("🚕", "cab", 7, "lái xe, màu vàng, taxi, xe cộ", "taxi", "cab cabbie car lai xe mau vang taxi co"),
    em!("🗄", "cabinet", 3, "tệp, tủ hồ sơ", "file cabinet", "cabinet file filing tep tu ho so"),
    em!("🚠", "cable", 7, "cáp treo trên núi, toa trần", "mountain cableway", "cable cableway gondola cap treo tren nui toa tran"),
    em!("🚂", "caboose", 7, "đầu máy xe lửa, động cơ, đường sắt, hơi nước, tàu hỏa", "locomotive", "caboose engine locomotive dau may xe lua dong co duong sat hoi nuoc tau hoa"),
    em!("🌵", "cactus", 4, "cây xương rồng, hạn hán, sa mạc, thiên nhiên, thực vật", "cactus", "cactus desert drought cay xuong rong han sa mac thien nhien thuc vat"),
    em!("🍰", "cake", 5, "bánh, miếng, món tráng miệng, ngọt", "shortcake", "cake dessert pastry banh mieng mon trang ngot"),
    em!("📅", "calendar", 2, "lịch, ngày", "calendar", "calendar date lich ngay"),
    em!("🤙", "call", 6, "bàn tay gọi cho tôi, gọi điện", "call me hand", "call hand hang ban tay goi cho toi dien"),
    em!("😌", "calm", 1, "mặt nhẹ nhõm", "relieved face", "calm face peace mat nhe nhom"),
    em!("📹", "camcorder", 2, "máy quay phim, máy quay video", "video camera", "camcorder camera tbt may quay phim video"),
    em!("🐪", "camel", 7, "cái bướu, con lạc đà, động vật, sa mạc", "camel", "camel animal desert cai buou con lac da dong vat sa mac"),
    em!("🎦", "camera", 5, "bộ phim, máy ảnh, máy quay, phim ảnh, rạp chiếu phim", "cinema", "camera cinema film bo phim may anh quay rap chieu"),
    em!("📷", "camera2", 2, "máy ảnh, video", "camera", "camera2 camera photo selfie may anh video"),
    em!("📸", "camera_with_flash", 2, "máy ảnh có đèn flash, video", "camera with flash", "camera_with_flash camera flash video den may anh co"),
    em!("🏕", "camping", 5, "cắm trại", "camping", "camping cam trai"),
    em!("🥫", "can", 6, "đóng hộp, thực phẩm", "canned food", "can canned food dong hop thuc pham"),
    em!("✖", "cancel", 7, "×, dấu, hủy, nhân, x", "multiply", "cancel multiplication dau huy nhan x"),
    em!("♋", "cancer", 1, "con cua, cự giải, cung hoàng đạo, lá số tử vi", "cancer", "cancer crab horoscope con cua cu giai cung hoang dao la so tu vi"),
    em!("🕎", "candelabrum", 3, "cây đèn menorah, cây đèn nến, giá đỡ nến, tôn giáo", "menorah", "candelabrum candlestick hanukkah cay den menorah nen gia do ton giao"),
    em!("🕯", "candle", 3, "ánh sáng, nến", "candle", "candle light anh sang nen"),
    em!("🍬", "candy", 5, "kẹo, món tráng miệng, ngọt", "candy", "candy cavities dessert keo mon trang mieng ngot"),
    em!("🍈", "cantaloupe", 5, "dưa, hoa quả", "melon", "cantaloupe fruit melon dua hoa qua"),
    em!("👲", "cap", 2, "mũ khang hy, người đàn ông đội mũ trung quốc", "person with skullcap", "cap chinese gua dan ong mu khang hy nguoi doi trung quoc"),
    em!("♑", "capricorn", 1, "con dê, cung hoàng đạo, lá số tử vi, ma kết", "capricorn", "capricorn goat horoscope con de cung hoang dao la so tu vi ma ket"),
    em!("🫣", "captivated", 7, "mặt hé mắt nhìn trộm, nhìn chằm chằm, nhìn lén, quyến rũ", "face with peeking eye", "captivated embarrass eye mat he nhin trom cham len quyen ru"),
    em!("🚓", "car", 7, "tuần tra, xe cảnh sát, xe hơi", "police car", "car 5 0 cops canh sat tuan tra xe hoi"),
    em!("🎴", "card", 5, "kiểu nhật bản, quân bài hình hoa, thiệp, trò chơi", "flower playing cards", "card cards flower hoa kieu nhat ban quan bai hinh thiep tro choi"),
    em!("📇", "card_index", 2, "chỉ mục thẻ, hộp danh thiếp", "card index", "card_index card index old chi muc the hop danh thiep"),
    em!("🗂", "card_index_dividers", 3, "dụng cụ chia chỉ mục thẻ", "card index dividers", "card_index_dividers card dividers index chi muc dung cu chia the"),
    em!("💛", "cardiac", 2, "cảm xúc, trái tim màu vàng, yêu", "yellow heart", "cardiac 143 emotion cam xuc mau vang trai tim yeu"),
    em!("🎠", "carousel", 5, "đu quay ngựa, giải trí", "carousel horse", "carousel entertainment horse du quay ngua giai tri"),
    em!("🎏", "carp", 5, "cờ cá chép, cờ dải, lễ kỷ niệm", "carp streamer", "carp celebration streamer ca chep co dai le ky niem"),
    em!("🪚", "carpenter", 7, "cắt, cưa mộc, dụng cụ, gỗ xẻ, thợ mộc", "carpentry saw", "carpenter carpentry cut cat cua moc dung cu go xe tho"),
    em!("🥕", "carrot", 6, "cà rốt, thức ăn, thực vật", "carrot", "carrot food vegetable ca rot thuc an vat"),
    em!("🛒", "cart", 7, "xe đẩy, xe mua hàng", "shopping cart", "cart shopping trolley mua hang xe day"),
    em!("🎰", "casino", 5, "cờ bạc, khe, máy giật xèng, trò chơi", "slot machine", "casino gamble gambling co bac khe may giat xeng tro choi"),
    em!("🥘", "casserole", 6, "chảo thức ăn nông, nồi đất, paella", "shallow pan of food", "casserole food paella chao thuc an nong noi dat"),
    em!("🏰", "castle", 5, "kiểu châu âu, lâu đài", "castle", "castle building european kieu chau au lau dai"),
    em!("🐈", "cat", 7, "động vật, mèo, thú cưng", "cat", "cat animal animals dong vat meo thu cung"),
    em!("🐱", "cat_face", 7, "động vật, mặt, mèo, thú cưng", "cat face", "cat_face animal cat face dong vat mat meo thu cung"),
    em!("😹", "cat_with_tears_of_joy", 1, "mặt mèo có nước mắt vui sướng, niềm vui", "cat with tears of joy", "cat_with_tears_of_joy animal cat face mat meo co nuoc vui suong niem"),
    em!("😼", "cat_with_wry_smile", 1, "châm biếm, con mèo, khuôn mặt, mặt mèo cười gượng, mỉa mai, nụ cười", "cat with wry smile", "cat_with_wry_smile animal cat face cham biem con meo khuon mat cuoi guong mia mai nu"),
    em!("🪍", "catch", 7, "bắt, bẫy, lưới, thu thập", "net with handle", "catch collect mesh bat bay luoi thu thap"),
    em!("🫌", "caterpillar", 7, "biến đổi, côn trùng, di cư, hoá bướm, hy vọng, mỏng manh, sâu bướm, thay đổi", "monarch butterfly", "caterpillar change fragile bien doi con trung di cu hoa buom hy vong mong manh sau thay"),
    em!("😦", "caught", 1, "mặt cau miệng há, mở, nhăn mặt", "frowning face with open mouth", "caught face frown mat cau mieng ha mo nhan"),
    em!("⚠", "caution", 1, "cảnh báo, thận trọng", "warning", "caution warning canh bao than trong"),
    em!("🥂", "celebrate", 6, "chạm cốc, chúc mừng, đồ uống, tiếng keng", "clinking glasses", "celebrate clink clinking cham coc chuc mung do uong tieng keng"),
    em!("🎅", "celebration", 5, "cha, claus, giáng sinh, lễ kỷ niệm, ông già noel, ông già noen, santa", "santa claus", "celebration christmas claus cha giang sinh le ky niem ong gia noel noen santa"),
    em!("📳", "cell", 2, "chế độ rung, điện thoại di động", "vibration mode", "cell communication mobile che do rung di dong dien thoai"),
    em!("🪦", "cemetery", 7, "an nghỉ, bia mộ, nghĩa địa, nghĩa trang", "headstone", "cemetery dead grave an nghi bia mo nghia dia trang"),
    em!("🤬", "censor", 6, "chửi rủa, chửi thề, mặt có các ký hiệu trên miệng, tức giận", "face with symbols on mouth", "censor cursing cussing chui rua the mat co cac ky hieu tren mieng tuc gian"),
    em!("🪇", "cha", 7, "âm nhạc, lắc, lục lạc, maraca, nhạc cụ, nhảy, tiệc tùng, trống", "maracas", "cha dance instrument am nhac lac luc maraca cu nhay tiec tung trong"),
    em!("⛓", "chain", 1, "dây xích", "chains", "chain chains day xich"),
    em!("💺", "chair", 2, "chỗ ngồi, ghế", "seat", "chair seat cho ngoi ghe"),
    em!("🪑", "chair2", 7, "chỗ ngồi, ghế", "chair", "chair2 chair seat sit cho ngoi ghe"),
    em!("🏆", "champion", 5, "chiến thắng, cúp, giải thưởng, thể thao, vô địch", "trophy", "champion champs prize chien thang cup giai thuong the thao vo dich"),
    em!("🪸", "change", 7, "đại dương, rặng, san hô", "coral", "change climate coral dai duong rang san ho"),
    em!("💒", "chapel", 2, "đám cưới, lãng mạn, nhà thờ nhỏ", "wedding", "chapel hitched nuptials dam cuoi lang man nha tho nho"),
    em!("📉", "chart", 2, "biểu đồ giảm, đồ thị, xu hướng, xuống", "chart decreasing", "chart data decreasing bieu do giam thi xu huong xuong"),
    em!("📈", "chart_increasing", 2, "biểu đồ tăng, đồ thị, tăng lên, tăng trưởng, xu hướng", "chart increasing", "chart_increasing chart data graph bieu do tang thi len truong xu huong"),
    em!("💹", "chart_increasing_with_yen", 2, "biểu đồ đồng yên tăng, tiền", "chart increasing with yen", "chart_increasing_with_yen bank chart currency bieu do dong yen tang tien"),
    em!("✅", "check", 7, "✓, dấu chọn đậm màu trắng, dấu tích, nút", "check mark button", "check button chon dau dam mau trang tich nut done yes"),
    em!("☑", "check_box_with_check", 1, "✓, dấu tích, hoàn thành, hộp kiểm có dấu chọn", "check box with check", "check_box_with_check ballot box chon dau tich hoan thanh hop kiem co"),
    em!("✔", "check_mark", 7, "✓, chọn, dấu kiểm, dấu tích", "check mark", "check_mark check checked chon dau kiem tich"),
    em!("🏁", "checkered", 5, "ca rô, chiến thắng, cờ ô vuông, cuộc đua, thể thao", "chequered flag", "checkered chequered finish ca ro chien thang co o vuong cuoc dua the thao"),
    em!("😀", "cheerful", 1, "mặt cười toe toét", "grinning face", "cheerful cheery face cuoi toe toet mat"),
    em!("📣", "cheering", 2, "cổ vũ, loa phóng thanh", "megaphone", "cheering megaphone sound co vu loa phong thanh"),
    em!("🫕", "cheese", 7, "lẩu phô mai, nấu chảy, nồi, sô cô la, thức ăn, trượt tuyết", "fondue", "cheese chocolate fondue lau pho mai nau chay noi so co la thuc an truot tuyet"),
    em!("🧀", "cheese_wedge", 6, "miếng pho mát, phô mai", "cheese wedge", "cheese_wedge cheese wedge mieng pho mat mai"),
    em!("🔪", "chef", 3, "dao làm bếp, dụng cụ, hocho, nấu nướng, vũ khí", "kitchen knife", "chef cooking hocho dao lam bep dung cu nau nuong vu khi"),
    em!("🧪", "chemist", 6, "khoa học, nhà hóa học, ống nghiệm, phòng thí nghiệm", "test tube", "chemist chemistry experiment hoa hoc khoa nha ong nghiem phong thi"),
    em!("🍒", "cherries", 5, "anh đào, hoa quả, màu đỏ, quả mọng, thực vật, trái cây", "cherries", "cherries berries cherry anh dao hoa qua mau do mong thuc vat trai cay"),
    em!("🌸", "cherry_blossom", 4, "hoa anh đào, thực vật", "cherry blossom", "cherry_blossom blossom cherry flower hoa anh dao thuc vat"),
    em!("♟", "chess", 1, "bịp, cờ, quân tốt, thí tốt", "chess pawn", "chess dupe expendable bip co quan tot thi"),
    em!("🐔", "chicken", 7, "chim, động vật, gà", "chicken", "chicken animal bird chim dong vat ga"),
    em!("🧆", "chickpea", 6, "đậu hồi, falafel, thịt viên", "falafel", "chickpea falafel meatball dau hoi thit vien"),
    em!("🧒", "child", 6, "giới tính chung, giới tính không xác định, trẻ em", "child", "child bright-eyed grandchild gioi tinh chung khong xac dinh tre em"),
    em!("🚸", "children_crossing", 7, "cho người đi bộ, đi qua, giao thông, qua đường cho trẻ em", "children crossing", "children_crossing child children crossing cho nguoi di bo qua giao thong duong tre em"),
    em!("🍪", "chip", 5, "bánh quy, món tráng miệng, ngọt", "cookie", "chip chocolate cookie banh quy mon trang mieng ngot"),
    em!("🐿", "chipmunk", 7, "con sóc, sóc chuột", "chipmunk", "chipmunk animal squirrel con soc chuot"),
    em!("🍫", "chocolate_bar", 5, "món tráng miệng, ngọt, thanh sô cô la", "chocolate bar", "chocolate_bar bar candy chocolate mon trang mieng ngot so co la thanh"),
    em!("🥩", "chop", 6, "bít tết, sườn cừu, sườn lợn, tảng thịt", "cut of meat", "chop cut lambchop bit tet suon cuu lon tang thit"),
    em!("🥢", "chopsticks", 6, "đũa", "chopsticks", "chopsticks hashi jeotgarak dua"),
    em!("✝", "christ", 7, "chữ thập, cơ đốc, thánh giá la-tinh, tôn giáo", "latin cross", "christ christian cross chu thap co doc thanh gia la-tinh ton giao"),
    em!("☦", "christian", 1, "cơ đốc, thập giá chính thống giáo, tôn giáo", "orthodox cross", "christian cross orthodox co doc thap gia chinh thong giao ton"),
    em!("🌲", "christmas", 4, "cây thông, cây thường xanh, giáng sinh, rừng", "evergreen tree", "christmas evergreen forest cay thong thuong xanh giang sinh rung"),
    em!("🎄", "christmas_tree", 5, "cây thông noel, giáng sinh, lễ kỷ niệm", "christmas tree", "christmas_tree celebration christmas tree cay thong noel giang sinh le ky niem"),
    em!("◉", "cicles", 7, "dấu chấm trong vòng tròn, hình tròn đồng tâm đặc, hình tròn rỗng chứa hình tròn đặc, mắt cá, quận", "hollow circle containing filled circle", "cicles circle circled dau cham trong vong tron hinh dong tam dac rong chua mat ca quan"),
    em!("🚬", "cigarette", 7, "hút thuốc, thuốc lá", "cigarette", "cigarette smoking hut thuoc la"),
    em!("🎞", "cinema", 5, "khung hình phim, rạp chiếu phim", "film frames", "cinema film frames khung hinh phim rap chieu"),
    em!("◎", "circle", 7, "đích, hình tròn đồng tâm, hình tròn kép", "concentric circles", "circle circles concentric dich hinh tron dong tam kep"),
    em!("◐", "circle_left_half_filled", 7, "hình tròn nửa trái đặc", "circle left half filled", "circle_left_half_filled circle filled half hinh tron nua trai dac"),
    em!("◒", "circle_lower_half_filled", 7, "hình tròn nửa dưới đặc", "circle lower half filled", "circle_lower_half_filled circle filled half hinh tron nua duoi dac"),
    em!("◑", "circle_right_half_filled", 7, "hình tròn nửa phải đặc", "circle right half filled", "circle_right_half_filled circle filled half hinh tron nua phai dac"),
    em!("◓", "circle_upper_half_filled", 7, "hình tròn nửa trên đặc", "circle upper half filled", "circle_upper_half_filled circle filled half hinh tron nua tren dac"),
    em!("◔", "circle_upper_right_quadrant", 7, "hình tròn góc phần tư phía trên bên phải đặc", "circle upper right quadrant filled", "circle_upper_right_quadrant circle filled quadrant hinh tron goc phan tu phia tren ben phai dac"),
    em!("◍", "circle_with_vertical_fill", 7, "hình tròn có sọc dọc", "circle with vertical fill", "circle_with_vertical_fill circle fill vertical hinh tron co soc doc"),
    em!("🎪", "circus", 5, "lều rạp xiếc", "circus tent", "circus tent leu rap xiec"),
    em!("🍋", "citrus", 5, "chanh tây, chua, họ cam quýt, hoa quả", "lemon", "citrus fruit lemon chanh tay chua ho cam quyt hoa qua"),
    em!("🏙", "city", 5, "khung cảnh thành phố", "cityscape", "city cityscape khung canh thanh pho"),
    em!("🌆", "cityscape_at_dusk", 4, "buổi tối, hoàng hôn, khung cảnh thành phố lúc chạng vạng, mặt trời lặn, phong cảnh", "cityscape at dusk", "cityscape_at_dusk at building city buoi toi hoang hon khung canh thanh pho luc chang vang mat troi lan phong"),
    em!("🪭", "clack", 7, "e thẹn, làm mát, múa, nóng, quạt giấy, tán tỉnh, vỗ cánh", "folding hand fan", "clack clap cool e then lam mat mua nong quat giay tan tinh vo canh"),
    em!("🗜", "clamp", 3, "cái kẹp, cặp, dụng cụ, nén", "clamp", "clamp compress tool cai kep cap dung cu nen"),
    em!("👏", "clap", 2, "hai bàn tay đang vỗ, vỗ tay", "clapping hands", "clap applause approval awesome hai ban tay dang vo votay"),
    em!("🏛", "classical_building", 5, "tòa nhà cổ điển", "classical building", "classical_building building classical co dien toa nha"),
    em!("🧐", "classy", 6, "giàu có, mặt với kính một mắt, ngột ngạt, thượng lưu", "face with monocle", "classy face fancy giau co mat voi kinh mot ngot ngat thuong luu"),
    em!("✊", "clenched", 7, "cú đấm, đoàn kết, nắm đấm giơ lên, nắm tay, siết chặt", "raised fist", "clenched fist hand cu dam doan ket nam gio len tay siet chat"),
    em!("🧗", "climb", 6, "người đang leo núi, người leo trèo, người phụ nữ leo núi, nhà leo núi", "person climbing", "climb climber climbing leo nui treo nguoi dang phu nu nha"),
    em!("📋", "clipboard", 2, "bảng ghi nhớ, ghi chú, việc cần làm", "clipboard", "clipboard do list bang ghi nho chu viec can lam"),
    em!("🕙", "clock", 3, "00, 10, 10:00, đồng hồ, giờ, mười", "ten o’clock", "clock 0 10 00 dong ho gio muoi"),
    em!("🔃", "clockwise_vertical_arrows", 3, "mũi tên thẳng đứng theo chiều kim đồng hồ, tải lại", "clockwise vertical arrows", "clockwise_vertical_arrows arrow arrows clockwise chieu kim dong ho mui ten thang dung theo tai lai"),
    em!("😓", "close", 1, "lạnh, mặt chán nản với mồ hôi", "downcast face with sweat", "close cold downcast lanh mat chan nan voi mo hoi"),
    em!("😙", "closed", 1, "cười, hôn, mắt, mặt", "kissing face with smiling eyes", "closed 143 date cuoi hon mat"),
    em!("📕", "closed_book", 2, "đóng, giáo dục, sách", "closed book", "closed_book book closed education dong giao duc sach"),
    em!("📪", "closed_mailbox_with_lowered", 2, "hòm thư, hộp thư được đóng với lá cờ nằm ngang", "closed mailbox with lowered flag", "closed_mailbox_with_lowered closed flag lowered dong hom thu hop duoc voi la co nam ngang"),
    em!("📫", "closed_mailbox_with_raised_flag", 2, "hòm thư, hộp thư được đóng với lá cờ đứng", "closed mailbox with raised flag", "closed_mailbox_with_raised_flag closed communication flag dong hom thu hop duoc voi la co dung"),
    em!("🌂", "closed_umbrella", 4, "chiếc ô, mưa, ô đã đóng, quần áo", "closed umbrella", "closed_umbrella closed clothing rain chiec o mua da dong quan ao"),
    em!("👛", "clothes", 2, "đồng tiền, quần áo, tiền xu, ví", "purse", "clothes clothing coin dong tien quan ao xu vi"),
    em!("👘", "clothing", 2, "kimono, quần áo", "kimono", "clothing comfortable kimono quan ao"),
    em!("🌨", "cloud", 4, "đám mây với tuyết, lạnh", "cloud with snow", "cloud cold snow dam may voi tuyet lanh"),
    em!("☁", "cloud2", 1, "âm u, đám mây, thời tiết", "cloud", "cloud2 cloud weather am u dam may thoi tiet"),
    em!("🌩", "cloud_with_lightning", 4, "đám mây với tia chớp, sét, thời tiết", "cloud with lightning", "cloud_with_lightning cloud lightning weather dam may voi tia chop set thoi tiet"),
    em!("⛈", "cloud_with_lightning_and_rain", 1, "đám mây kèm chớp và mưa, đám mây với tia chớp và mưa, sấm", "cloud with lightning and rain", "cloud_with_lightning_and_rain cloud lightning rain dam may kem chop va mua voi tia sam"),
    em!("🌧", "cloud_with_rain", 4, "mây và mưa", "cloud with rain", "cloud_with_rain cloud rain weather may va mua"),
    em!("🍀", "clover", 5, "4, cỏ bốn lá, lá cây, thực vật", "four leaf clover", "clover 4 four bon co la cay thuc vat"),
    em!("🤡", "clown", 6, "hề, mặt", "clown face", "clown face he mat"),
    em!("♣", "club_suit", 1, "bộ bài nhép, bộ nhép, trò chơi", "club suit", "club_suit card club clubs bai bo nhep tro choi"),
    em!("🫆", "clue", 7, "danh tính, dấu vân tay, pháp y, sự an toàn", "fingerprint", "clue crime detective danh tinh dau van tay phap y su an toan"),
    em!("👝", "clutch_bag", 2, "quần áo, túi cắp nách, túi nhỏ", "clutch bag", "clutch_bag bag clothes clothing quan ao tui cap nach nho"),
    em!("🪳", "cockroach", 7, "con gián, côn trùng, động vật", "cockroach", "cockroach animal insect con gian trung dong vat"),
    em!("🍸", "cocktail_glass", 5, "cocktail, đồ uống, ly, quán bar", "cocktail glass", "cocktail_glass alcohol bar booze cocktail do uong ly quan"),
    em!("🥥", "coconut", 6, "cây dừa, pina colada", "coconut", "coconut colada palm cay dua pina"),
    em!("☕", "coffee", 1, "buổi sáng, cà phê, caffeine, chai, đồ uống, nóng hổi, trà", "hot beverage", "coffee beverage cafe caffeine buoi sang ca phe chai do uong nong hoi tra caphe"),
    em!("⚰", "coffin", 1, "cái chết, quan tài", "coffin", "coffin dead death cai chet quan tai"),
    em!("⚙", "cog", 1, "bánh răng, dụng cụ", "gear", "cog cogwheel gear banh rang dung cu"),
    em!("🪙", "coin", 7, "bạc, đô la, đồng tiền, euro, giàu, kho báu, kim loại, vàng", "coin", "coin dollar euro bac do la dong tien giau kho bau kim loai vang"),
    em!("🍍", "colada", 5, "dứa, hoa quả, nhiệt đới", "pineapple", "colada fruit pina dua hoa qua nhiet doi"),
    em!("💧", "cold", 2, "giọt nước, hài hước, lạnh, mồ hôi, rơi", "droplet", "cold comic drop giot nuoc hai huoc lanh mo hoi roi"),
    em!("🥶", "cold_face", 6, "đóng băng, lạnh cứng, mặt lạnh, mặt xanh, tê cóng", "cold face", "cold_face blue blue-faced cold dong bang lanh cung mat xanh te cong"),
    em!("📌", "collage", 2, "cái ghim, đinh ghim", "pushpin", "collage pin pushpin cai ghim dinh"),
    em!("🤼", "combat", 6, "đô vật, giải đấu vật, người chơi vật, trên võ đài", "people wrestling", "combat duel grapple dau vat do giai nguoi choi tren vo dai"),
    em!("☄", "comet", 1, "sao chổi, vũ trụ", "comet", "comet space sao choi vu tru"),
    em!("🫂", "comfort", 7, "cảm ơn, hai người ôm nhau, tạm biệt, tình bạn, tình yêu, xin chào", "people hugging", "comfort embrace farewell cam on hai nguoi om nhau tam biet tinh ban yeu xin chao"),
    em!("💠", "comic", 2, "bên trong, hài hước, hình học, hình thoi có chấm, hình thoi có dấu chấm", "diamond with a dot", "comic diamond dot ben trong hai huoc hinh hoc thoi co cham dau"),
    em!("📠", "communication", 2, "máy fax", "fax machine", "communication fax machine may"),
    em!("🧭", "compass", 6, "điều hướng, định hướng, la bàn, từ tính", "compass", "compass direction magnetic dieu huong dinh la ban tu tinh"),
    em!("🖥", "computer", 3, "màn hình, máy tính để bàn", "desktop computer", "computer desktop monitor man hinh may tinh de ban"),
    em!("💽", "computer_disk", 2, "đĩa máy tính, đĩa mini, quang học", "computer disk", "computer_disk computer disk minidisk dia may tinh mini quang hoc"),
    em!("🖱", "computer_mouse", 3, "chuột máy tính", "computer mouse", "computer_mouse computer mouse chuot may tinh"),
    em!("😣", "concentrate", 1, "đau đầu, mặt kiên nhẫn, tập trung", "persevering face", "concentrate concentration face dau kien nhan mat tap trung"),
    em!("🫙", "condiment", 7, "bình đựng, cửa hàng, gia vị, nước sốt, thùng chứa, trống rỗng", "jar", "condiment container empty binh dung cua hang gia vi nuoc sot thung chua trong rong"),
    em!("🎊", "confetti_ball", 5, "bóng hoa giấy, bữa tiệc, lễ kỷ niệm, quả bóng", "confetti ball", "confetti_ball ball celebrate celebration bong hoa giay bua tiec le ky niem qua"),
    em!("🫤", "confused", 7, "buồn chán, hoài nghi, không chắc chắn, mặt có miệng xiên, thất vọng", "face with diagonal mouth", "confused confusion diagonal buon chan hoai nghi khong chac mat co mieng xien that vong"),
    em!("🚩", "construction", 7, "cờ tam giác, đánh dấu, xây dựng", "triangular flag", "construction flag golf co tam giac danh dau xay dung"),
    em!("🔭", "contact", 3, "dụng cụ, khoa học, kính viễn vọng", "telescope", "contact extraterrestrial science dung cu khoa hoc kinh vien vong"),
    em!("◈", "containing", 7, "hình kim cương rỗng chứa hình kim cương đặc", "hollow diamond containing filled diamond", "containing diamond filled hinh kim cuong rong chua dac"),
    em!("🎛", "control", 5, "nhạc, núm điều khiển", "control knobs", "control knobs music dieu khien nhac num"),
    em!("🎮", "controller", 5, "giải trí, tay điều khiển, thiết bị điều khiển, trò chơi điện tử", "video game", "controller entertainment game giai tri tay dieu khien thiet bi tro choi dien tu"),
    em!("🥨", "convoluted", 6, "bánh quy xoắn", "pretzel", "convoluted pretzel twisted banh quy xoan"),
    em!("🍚", "cooked", 5, "cơm, gạo, nấu chín", "cooked rice", "cooked food rice com gao nau chin"),
    em!("🥠", "cookie", 6, "bánh quy may mắn, tiên tri", "fortune cookie", "cookie fortune prophecy banh quy may man tien tri"),
    em!("🍳", "cooking", 5, "cái chảo, chiên, nấu ăn, trứng", "cooking", "cooking breakfast easy cai chao chien nau an trung"),
    em!("🆒", "cool_button", 7, "mát, nút cool", "cool button", "cool_button button cool mat nut"),
    em!("🚁", "copter", 7, "máy bay trực thăng, xe cộ", "helicopter", "copter helicopter roflcopter may bay truc thang xe co"),
    em!("🪢", "cord", 7, "bện, buộc, dây thừng, nút thắt, rối, xoắn", "knot", "cord knot rope ben buoc day thung nut that roi xoan"),
    em!("🌽", "corn", 4, "bắp, ngô", "ear of corn", "corn crops ear bap ngo"),
    em!("🪌", "correction", 7, "chà xát, hoàn tác, loại bỏ, lỗi, sai sót, sửa đổi, tẩy, vẽ, viết, xoá", "eraser", "correction delete drawing cha xat hoan tac loai bo loi sai sot sua doi tay ve viet xoa"),
    em!("💄", "cosmetics", 2, "mỹ phẩm, son môi, trang điểm", "lipstick", "cosmetics date lipstick my pham son moi trang diem"),
    em!("😫", "cost", 1, "mặt mệt mỏi", "tired face", "cost face feels mat met moi"),
    em!("🛋", "couch", 7, "đi văng, ghế dài và đèn, khách sạn", "couch and lamp", "couch hotel lamp den di vang ghe dai va khach san"),
    em!("💑", "couple_with_heart", 2, "cặp đôi với trái tim, yêu", "couple with heart", "couple_with_heart anniversary babe bae cap doi voi trai tim yeu"),
    em!("🐄", "cow", 7, "bò cái, bò sữa, động vật, trang trại", "cow", "cow animal animals bo cai sua dong vat trang trai"),
    em!("🐮", "cow_face", 7, "bò cái, động vật, mặt, sữa, trang trại", "cow face", "cow_face animal cow face bo cai dong vat mat sua trang trai"),
    em!("🤠", "cowboy", 6, "mặt đội mũ cao bồi, nữ cao bồi", "cowboy hat face", "cowboy cowgirl face cao boi mat doi mu nu"),
    em!("🦀", "crab", 6, "cua, cung cự giải, cung hoàng đạo", "crab", "crab cancer zodiac cua cung cu giai hoang dao"),
    em!("🔓", "cracked", 3, "khóa, mở", "unlocked", "cracked lock open khoa mo"),
    em!("🍘", "cracker", 5, "bánh quy giòn, gạo, thực phẩm", "rice cracker", "cracker food rice banh quy gion gao thuc pham"),
    em!("🖍", "crayon", 3, "bút sáp màu", "crayon", "crayon but sap mau"),
    em!("🫨", "crazy", 7, "choáng, động đất, hốt hoảng, lắc, mặt, ngạc nhiên, rung, sốc, sửng sốt, wow", "shaking face", "crazy daze earthquake choang dong dat hot hoang lac mat ngac nhien rung soc sung sot wow"),
    em!("🍦", "cream", 5, "cái kem, mềm, món tráng miệng, ngọt", "soft ice cream", "cream dessert food cai kem mem mon trang mieng ngot"),
    em!("👹", "creature", 2, "mặt quỷ, quái vật, quỷ ăn thịt người, sinh vật, truyện cổ tích, tưởng tượng", "ogre", "creature devil face mat quy quai vat an thit nguoi sinh truyen co tich tuong"),
    em!("💳", "credit_card", 2, "ngân hàng, thanh toán, thẻ tín dụng, tiền", "credit card", "credit_card bank card cash ngan hang thanh toan the tin dung tien"),
    em!("🌒", "crescent", 4, "mặt trăng, trăng lưỡi liềm đầu tháng, tròn dần", "waxing crescent moon", "crescent dreams moon luoi liem mat trang dau thang tron dan"),
    em!("🌙", "crescent_moon", 4, "mặt trăng, trăng lưỡi liềm", "crescent moon", "crescent_moon crescent moon ramadan luoi liem mat trang"),
    em!("🦗", "cricket", 6, "bọ, bộ cánh thẳng, châu chấu, côn trùng, dế, động vật", "cricket", "cricket animal bug bo canh thang chau con trung de dong vat"),
    em!("🏏", "cricket_game", 5, "gậy đánh bóng, quả bóng, trò chơi cricket", "cricket game", "cricket_game ball bat cricket gay danh bong qua tro choi"),
    em!("🐊", "crocodile", 7, "cá sấu, động vật, sở thú", "crocodile", "crocodile animal zoo ca sau dong vat so thu"),
    em!("🤞", "cross", 6, "bàn tay, hai ngón tay bắt chéo, may mắn", "crossed fingers", "cross crossed finger ban tay cheo hai ngon bat may man"),
    em!("❎", "cross_mark_button", 7, "dấu nhân, hình vuông, nút dấu gạch chéo", "cross mark button", "cross_mark_button button cross dau nhan hinh vuong nut gach cheo"),
    em!("🫰", "crossed", 7, "bàn tay với ngón trỏ và ngón cái bắt chéo, búng tay, đắt tiền, tiền bạc, tình yêu, trái tim", "hand with index finger and thumb crossed", "crossed 3 expensive ban tay voi ngon tro va cai bat cheo bung dat tien bac tinh yeu trai tim"),
    em!("🎌", "crossed_flags", 5, "cờ bắt chéo, gạch chéo, kiểu nhật bản, lễ kỷ niệm", "crossed flags", "crossed_flags celebration cross crossed bat cheo co gach kieu nhat ban le ky niem"),
    em!("⚔", "crossed_swords", 1, "kiếm bắt chéo, vũ khí", "crossed swords", "crossed_swords crossed swords weapon bat cheo kiem vu khi"),
    em!("😵", "crossedout", 1, "mặt chóng mặt, mệt, ốm", "face with crossed-out eyes", "crossedout crossed-out dead dizzy chong mat met om"),
    em!("👑", "crown", 2, "gia đình hoàng gia, nữ hoàng, quần áo, vua, vương miện", "crown", "crown clothing family gia dinh hoang nu quan ao vua vuong mien"),
    em!("😢", "cry", 1, "buồn, khóc, mặt, nước mắt", "crying face", "cry awful crying buon khoc mat nuoc"),
    em!("😩", "crying", 1, "mặt kiệt sức, mệt mỏi", "weary face", "crying face fail kiet suc mat met moi"),
    em!("😿", "crying_cat", 1, "buồn, mặt mèo đang khóc, nước mắt", "crying cat", "crying_cat animal cat cry buon khoc mat meo dang nuoc"),
    em!("🔮", "crystal_ball", 3, "dụng cụ, giả tưởng, quả bóng, quả cầu pha lê, truyện cổ tích, vận may", "crystal ball", "crystal_ball ball crystal fairy dung cu gia tuong pha le qua bong cau truyen co tich van may"),
    em!("🥒", "cucumber", 6, "dưa chua, dưa chuột, thức ăn, thực vật", "cucumber", "cucumber food pickle dua chua chuot thuc an vat"),
    em!("🥤", "cup", 6, "cốc, mạch nha, nước ép, ống hút, soda, uống", "cup with straw", "cup drink juice coc mach nha nuoc ep ong hut soda uong"),
    em!("🪉", "cupid", 7, "âm nhạc, dàn nhạc, nhạc cụ, thần tình yêu", "harp", "cupid harp instrument am nhac dan cu than tinh yeu"),
    em!("🤲", "cupped", 6, "hai bàn tay chạm vào nhau, lời cầu nguyện", "palms up together", "cupped dua hands cau nguyen hai ban tay cham vao nhau loi"),
    em!("➿", "curl", 7, "cong, vòng lặp đôi, vòng lặp kép", "double curly loop", "curl curly double cong kep vong lap doi"),
    em!("🥌", "curling", 6, "bi đá trên băng, trò chơi", "curling stone", "curling game rock bi da tren bang tro choi"),
    em!("🦱", "curly_hair", 6, "quăn, tóc xoăn, xù", "curly hair", "curly_hair afro curly hair quan toc xoan xu"),
    em!("➰", "curly_loop", 7, "cong, vòng lặp", "curly loop", "curly_loop curl curly loop cong vong lap"),
    em!("💱", "currency_exchange", 2, "đổi tiền, ngân hàng, tiền tệ", "currency exchange", "currency_exchange bank currency exchange doi tien ngan hang te"),
    em!("🍛", "curry", 5, "cơm cà ri", "curry rice", "curry food rice ca ri com"),
    em!("🍮", "custard", 5, "bánh trứng, món tráng miệng, ngọt", "custard", "custard dessert pudding banh trung mon trang mieng ngot"),
    em!("🛃", "customs", 7, "hải quan", "customs", "customs packing hai quan"),
    em!("✂", "cut", 7, "cắt, dụng cụ, kéo", "scissors", "cut cutting paper cat dung cu keo"),
    em!("🌀", "cyclone", 4, "bão, choáng váng, hình lốc xoáy", "cyclone", "cyclone dizzy hurricane bao choang vang hinh loc xoay"),
    em!("🗡", "dagger", 3, "dao găm, nguy hiểm, vũ khí", "dagger", "dagger knife weapon dao gam nguy hiem vu khi"),
    em!("🕺", "dance", 3, "người đàn ông đang khiêu vũ", "man dancing", "dance dancer dancing khieu vu nguoi dan ong dang"),
    em!("⚡", "danger", 1, "cú đánh, điện cao thế, nguy hiểm, sét, tự nhiên", "high voltage", "danger electric electricity cu danh dien cao the nguy hiem set tu nhien"),
    em!("🍡", "dango", 5, "bánh trôi nhật bản, món kiểu nhật bản, món tráng miệng, ngọt, que", "dango", "dango dessert japanese banh troi nhat ban mon kieu trang mieng ngot que"),
    em!("🏿", "dark", 5, "loại 6, màu da tối", "dark skin tone", "dark 6 skin loai mau da toi"),
    em!("🕶", "dark2", 3, "bóng tối, đeo kính, kính mắt, kính râm", "sunglasses", "dark2 dark eye eyewear bong toi deo kinh mat ram"),
    em!("〰", "dash", 7, "dấu gạch ngang lượn sóng", "wavy dash", "dash punctuation wavy dau gach ngang luon song"),
    em!("😗", "date", 1, "hôn, mặt", "kissing face", "date 143 dating hon mat"),
    em!("💋", "dating", 2, "dấu nụ hôn, môi", "kiss mark", "dating emotion heart dau nu hon moi"),
    em!("✡", "david", 7, "david, ngôi sao sáu cánh, người do thái, tôn giáo", "star of david", "david jew jewish do thai ngoi sao sau canh nguoi ton giao"),
    em!("🧖", "day", 6, "mát xa, người ở trong phòng xông hơi, người phụ nữ trong phòng xông hơi, nhà tắm hơi, sang chảnh, spa, thư giãn", "person in steamy room", "day luxurious pamper mat xa nguoi o trong phong xong hoi phu nu nha tam sang chanh spa thu gian"),
    em!("🧏", "deaf_person", 6, "điếc, hỗ trợ tiếp cận, nghe, người khiếm thính, tai", "deaf person", "deaf_person accessibility deaf ear diec ho tro tiep can khiem thinh nghe nguoi tai"),
    em!("🌳", "deciduous", 4, "cây rụng lá, rơi", "deciduous tree", "deciduous forest green cay rung la roi"),
    em!("🪴", "decor", 7, "chậu cây, mọc, nhà, nuôi dưỡng, thực vật, trang trí, trồng trong chậu", "potted plant", "decor grow house chau cay moc nha nuoi duong thuc vat trang tri trong"),
    em!("💟", "decoration", 2, "hình trang trí trái tim", "heart decoration", "decoration 143 emotion hinh trang tri trai tim"),
    em!("🦌", "deer", 6, "động vật, hươu", "deer", "deer animal dong vat huou"),
    em!("🪯", "deg", 7, "biểu tượng khanda, deg tegh fateh, đức tin, khalsa, sikh giáo, tôn giáo", "khanda", "deg fateh khalsa bieu tuong khanda tegh duc tin sikh giao ton"),
    em!("😋", "delicious", 1, "cười, mặt thưởng thức món ngon, ngon tuyệt", "face savoring food", "delicious eat face cuoi mat thuong thuc mon ngon tuyet"),
    em!("📨", "delivering", 2, "email, nhận, phong bì thư đến", "incoming envelope", "delivering e-mail email nhan phong bi thu den"),
    em!("🚚", "delivery_truck", 7, "xe tải giao hàng", "delivery truck", "delivery_truck car delivery drive giao hang xe tai"),
    em!("😈", "demon", 1, "mặt cười có sừng, truyện cổ tích, tưởng tượng", "smiling face with horns", "demon devil evil cuoi mat co sung truyen tich tuong"),
    em!("🦷", "dentist", 6, "nha sĩ, răng, trắng ngọc", "tooth", "dentist pearly teeth nha si rang trang ngoc"),
    em!("🏬", "department_store", 5, "cửa hàng bách hóa", "department store", "department_store building department store cua hang bach hoa"),
    em!("🫥", "depressed", 7, "ẩn, biến mất, chán nản, hướng nội, mặt có đường viền chấm chấm, thất vọng, vô hình", "dotted line face", "depressed disappear dotted an bien mat chan nan huong noi co duong vien cham that vong vo hinh"),
    em!("🏚", "derelict", 5, "ngôi nhà bỏ hoang", "derelict house", "derelict home house bo hoang ngoi nha"),
    em!("🏜", "desert", 5, "sa mạc", "desert", "desert sa mac"),
    em!("🏝", "desert_island", 5, "đảo, hoang", "desert island", "desert_island desert island dao hoang"),
    em!("🍧", "dessert", 5, "đá bào, kem, món tráng miệng, ngọt", "shaved ice", "dessert ice restaurant bao da kem mon trang mieng ngot"),
    em!("🕵", "detective", 3, "gián điệp, thám tử, trinh thám", "detective", "detective sleuth spy gian diep tham tu trinh"),
    em!("💍", "diamond", 2, "kim cương, nhẫn", "ring", "diamond engaged engagement kim cuong nhan"),
    em!("♦", "diamond_suit", 1, "bộ bài rô, bộ rô, trò chơi", "diamond suit", "diamond_suit card diamond game bai bo ro tro choi"),
    em!("🧷", "diaper", 6, "chất thải, ghim băng, tã", "safety pin", "diaper pin punk chat thai ghim bang ta"),
    em!("🎲", "dice", 5, "con xúc xắc, gieo xúc xắc, trò chơi, trò xúc xắc", "game die", "dice die entertainment con xuc xac gieo tro choi"),
    em!("⛽", "diesel", 1, "bơm nhiên liệu, diesel, gas, khí, trạm bơm", "fuel pump", "diesel fuel fuelpump bom nhien lieu gas khi tram"),
    em!("☯", "difficult", 1, "âm, dương, người theo đạo, tôn giáo", "yin yang", "difficult lives religion am dao duong nguoi theo ton giao"),
    em!("🦖", "dinosaur", 6, "khủng long bạo chúa", "t-rex", "dinosaur rex t khung long bao chua"),
    em!("🍇", "dionysus", 5, "chùm nho, hoa quả", "grapes", "dionysus fruit grape chum nho hoa qua"),
    em!("🫠", "disappear", 7, "biến mất, chất lỏng, hòa tan, mặt tan chảy", "melting face", "disappear dissolve embarrassed bien mat chat long hoa tan chay"),
    em!("🙎", "disappointed", 1, "cáu kỉnh, cử chỉ, hờn dỗi, người đang bĩu môi, nhăn nhó, thất vọng", "person pouting", "disappointed downtrodden frown biu moi cau kinh cu chi hon doi nguoi dang nhan nho that vong"),
    em!("🤨", "disapproval", 6, "hoài nghi, mặt với lông mày rướn lên, ngờ vực", "face with raised eyebrow", "disapproval disbelief distrust hoai nghi mat voi long may ruon len ngo vuc"),
    em!("🥏", "disc", 6, "đĩa bay trò chơi, ném đĩa", "flying disc", "disc flying ultimate dia bay tro choi nem"),
    em!("♯", "dise", 1, "âm nhạc, cao, nốt, thăng", "sharp", "dise diese diesis music am nhac cao not thang"),
    em!("🥸", "disguise", 6, "ẩn danh, gián điệp, kính, lông mày, mặt trá hình, mũi, người, ngụy trang, râu, ria mép", "disguised face", "disguise eyebrow face an danh gian diep kinh long may mat tra hinh mui nguoi nguy trang rau ria mep"),
    em!("🫳", "dismiss", 7, "bàn tay có lòng bàn tay hướng xuống, đuổi, thả, xua, xuỵt", "palm down hand", "dismiss down drop ban tay co long huong xuong duoi tha xua xuyt"),
    em!("🥽", "dive", 6, "bảo vệ mắt, bơi, hàn, kính bảo hộ", "goggles", "dive eye goggles bao ve mat boi han kinh ho"),
    em!("➗", "divide", 7, "÷, chia, dấu, toán", "divide", "divide division chia dau toan"),
    em!("🤿", "diving", 6, "bình dưỡng khí, bình ôxy, mặt nạ lặn, ống thở", "diving mask", "diving mask scuba binh duong khi oxy lan mat na ong tho"),
    em!("🪔", "diya", 7, "dầu, đèn, diya", "diya lamp", "diya lamp light dau den"),
    em!("💫", "dizzy", 2, "choáng váng, hài hước, ngôi sao", "dizzy", "dizzy comic shining choang vang hai huoc ngoi sao"),
    em!("🧞", "djinn", 6, "chà đèn thần, điều ước, huyền bí, kỳ ảo, ma thần, thần đèn", "genie", "djinn fantasy genie cha den than dieu uoc huyen bi ky ao ma"),
    em!("⛔", "do", 1, "cấm vào, giao thông, không cho phép, lối vào", "no entry", "do entry fail cam vao giao thong khong cho phep loi"),
    em!("💊", "doctor", 2, "bác sĩ, bệnh, viên thuốc, vitamin", "pill", "doctor drugs medicated bac si benh thuoc vien vitamin"),
    em!("📄", "document", 2, "tài liệu, trang hướng lên trên", "page facing up", "document facing page tai lieu trang huong len tren"),
    em!("🦤", "dodo", 6, "chim cưu, động vật, gà dodo, lớn, mauritius, tuyệt chủng", "dodo", "dodo animal bird chim cuu dong vat ga lon mauritius tuyet chung"),
    em!("🐕", "dog", 7, "chó, thú cưng", "dog", "dog animal animals cho thu cung"),
    em!("🐶", "dog_face", 7, "cún, động vật, mặt, thú cưng", "dog face", "dog_face adorbs animal dog cun dong vat mat thu cung"),
    em!("💵", "dollar_banknote", 2, "hoá đơn, tiền giấy đô la, tiền tệ", "dollar banknote", "dollar_banknote bank banknote bill do la hoa don tien giay te"),
    em!("🐬", "dolphin", 7, "bãi biển, cá heo, chân chèo, đại dương, động vật", "dolphin", "dolphin animal beach bai bien ca heo chan cheo dai duong dong vat"),
    em!("⏳", "done", 7, "bộ định thời, đồng hồ cát đang chảy", "hourglass not done", "done flowing hourglass bo dinh thoi cat dong ho dang chay"),
    em!("🫏", "donkey", 7, "bướng bỉnh, con la, con lừa, động vật có vú, lừa thồ", "donkey", "donkey animal ass burro buong binh con la lua dong vat co vu tho"),
    em!("🚪", "door", 7, "cửa sau, cửa trước", "door", "door back closet cua sau truoc"),
    em!("🔯", "dotted", 3, "may mắn, ngôi sao sáu cánh có dấu chấm", "dotted six-pointed star", "dotted fortune jewish may man ngoi sao sau canh co dau cham"),
    em!("◌", "dotted_circle", 7, "hình tròn chấm chấm", "dotted circle", "dotted_circle circle dotted hinh tron cham"),
    em!("🤷", "doubt", 6, "ai mà biết được, có thể, hững hờ, không biết, nghi ngờ, người nhún vai, sao cũng được, thờ ơ", "person shrugging", "doubt dunno guess ai ma biet duoc co the hung ho khong nghi ngo nguoi nhun vai sao cung tho o"),
    em!("🍩", "doughnut", 5, "bánh rán vòng, món tráng miệng, ngọt", "doughnut", "doughnut breakfast dessert donut banh ran vong mon trang mieng ngot"),
    em!("🕊", "dove", 3, "bay, bồ câu, chim, hòa bình", "dove", "dove bird fly bay bo cau chim hoa binh"),
    em!("🔻", "down", 3, "hình học, tam giác màu đỏ trỏ xuống dưới", "red triangle pointed down", "down geometric pointed do hinh hoc tam giac mau tro xuong duoi"),
    em!("⬇", "down_arrow", 3, "chính, hướng, mũi tên xuống, nam", "down arrow", "down_arrow arrow cardinal direction chinh huong mui ten xuong nam"),
    em!("↙", "down_left_arrow", 3, "mũi tên xuống bên trái, nhiều hướng, tây nam", "down-left arrow", "down_left_arrow arrow direction down-left huong mui ten xuong ben trai nhieu tay nam"),
    em!("↘", "down_right_arrow", 3, "đông nam, mũi tên xuống bên phải, nhiều hướng", "down-right arrow", "down_right_arrow arrow direction down-right dong nam huong mui ten xuong ben phai nhieu"),
    em!("▾", "downpointing", 7, "hình tam giác nhỏ đặc hướng xuống", "filled down-pointing small triangle", "downpointing down-pointing filled small hinh tam giac nho dac huong xuong"),
    em!("↧", "downwards_arrow_from_bar", 3, "mũi tên hướng xuống từ thanh", "downwards arrow from bar", "downwards_arrow_from_bar arrow bar downwards mui ten huong xuong tu thanh"),
    em!("🔽", "downwards_button", 3, "đỏ, mũi tên, nút đi xuống", "downwards button", "downwards_button arrow button down do mui ten nut di xuong"),
    em!("↡", "downwards_two_headed_arrow", 3, "mũi tên hướng xuống hai đầu", "downwards two headed arrow", "downwards_two_headed_arrow arrow downwards headed mui ten huong xuong hai dau"),
    em!("🐉", "dragon", 7, "động vật, hiệp sĩ, rồng, truyện cổ tích", "dragon", "dragon animal fairy dong vat hiep si rong truyen co tich"),
    em!("🐲", "dragon_face", 7, "khuôn mặt, mặt rồng, truyện cổ tích", "dragon face", "dragon_face animal dragon face khuon mat rong truyen co tich"),
    em!("🌜", "dreams", 4, "mặt trăng, phần tư, trăng hạ huyền hình mặt người", "last quarter moon face", "dreams face last mat trang phan tu ha huyen hinh nguoi"),
    em!("👗", "dress", 2, "mua sắm, quần áo, váy", "dress", "dress clothes clothing mua sam quan ao vay"),
    em!("🥛", "drink", 6, "cốc, đồ uống, sữa", "glass of milk", "drink glass milk coc do uong sua"),
    em!("🚰", "drinking", 7, "nước, uống được", "potable water", "drinking potable water nuoc uong duoc"),
    em!("🫟", "drip", 7, "bắn tung tóe, ngày lễ, sơn, tràn, vết ố", "splatter", "drip holi ink ban tung toe ngay le son tran vet o"),
    em!("🤤", "drooling", 6, "mặt chảy dãi", "drooling face", "drooling face chay dai mat"),
    em!("🚦", "drove", 7, "biển báo, đèn giao thông dọc", "vertical traffic light", "drove intersection light bien bao den giao thong doc"),
    em!("🥁", "drum", 6, "dùi trống, nhạc", "drum", "drum drumsticks music dui trong nhac"),
    em!("🚱", "dry", 7, "không dùng để uống, nước không uống được", "non-potable water", "dry non-drinking non-potable khong dung de uong duoc nuoc"),
    em!("🦆", "duck", 6, "chim, động vật, vịt", "duck", "duck animal bird chim dong vat vit"),
    em!("🥟", "dumpling", 6, "bánh bao, sủi cảo", "dumpling", "dumpling empanada gyōza banh bao sui cao"),
    em!("🥵", "dying", 6, "đỏ mặt, đổ mồ hôi, mặt nóng, sốc nhiệt, sốt", "hot face", "dying face feverish do mat mo hoi nong soc nhiet sot"),
    em!("🧨", "dynamite", 6, "pháo hoa, thuốc nổ", "firecracker", "dynamite explosive fire no phao hoa thuoc"),
    em!("📧", "e_mail", 2, "email, thư", "e-mail", "e_mail e-mail email letter thu"),
    em!("🦅", "eagle", 6, "chim, đại bàng", "eagle", "eagle animal bird chim dai bang"),
    em!("👂", "ear", 7, "âm thanh, cơ thể, nghe, tai", "ear", "ear body ears am thanh co the nghe tai"),
    em!("🎧", "earbud", 5, "âm thanh, tai nghe", "headphone", "earbud headphone sound am thanh tai nghe"),
    em!("🌐", "earth", 4, "địa cầu, internet, kinh tuyến, trái đất, ttoàn thế giới, web", "globe with meridians", "earth globe internet dia cau kinh tuyen the gioi trai dat ttoan web"),
    em!("🥄", "eat", 6, "bộ đồ ăn, thìa", "spoon", "eat spoon tableware bo do an thia"),
    em!("🥚", "egg", 6, "bữa sáng, đồ ăn, trứng", "egg", "egg breakfast food bua sang do an trung"),
    em!("🕗", "eight_o_clock", 3, "00, 8, 8:00, đồng hồ, giờ, tám", "eight o’clock", "eight_o_clock 8 00 clock dong ho gio tam"),
    em!("🕣", "eight_thirty", 3, "8, 8:30, đồng hồ, tám giờ ba mươi phút", "eight-thirty", "eight_thirty 30 8 ba muoi dong ho tam gio phut"),
    em!("♪", "eighth", 1, "âm nhạc, nốt móc đơn, phần tám", "eighth note", "eighth music note am nhac moc don not phan tam"),
    em!("✴", "eightpointed", 7, "ngôi sao tám cánh", "eight-pointed star", "eightpointed eight-pointed star ngoi sao tam canh"),
    em!("⏏", "eject_button", 7, "nút tháo", "eject button", "eject_button button eject nut thao"),
    em!("🔌", "electric", 3, "phích cắm điện", "electric plug", "electric electricity plug dien phich cam"),
    em!("🐘", "elephant", 7, "động vật, voi", "elephant", "elephant animal dong vat voi"),
    em!("🛗", "elevator", 7, "kéo lên, khả năng tiếp cận, nhấc, thang máy", "elevator", "elevator accessibility hoist keo len kha nang tiep can nhac thang may"),
    em!("🕚", "eleven_o_clock", 3, "00, 11, 11:00, đồng hồ, mười một giờ", "eleven o’clock", "eleven_o_clock 11 00 clock dong ho gio muoi mot"),
    em!("🕦", "eleven_thirty", 3, "11, 11:30, đồng hồ, mười một giờ ba mươi phút", "eleven-thirty", "eleven_thirty 11 30 ba muoi dong ho mot gio phut"),
    em!("🧝", "elf", 6, "cổ tích, kỳ ảo, phép thuật, thần bí, tộc tiên, yêu ma, yêu tinh", "elf", "elf elves enchantment co tich ky ao phep thuat than bi toc tien yeu ma tinh"),
    em!("✉", "email", 7, "email, phong bì, thư", "envelope", "email e-mail envelope phong bi thu"),
    em!("🙈", "embarrassed", 1, "cấm, khỉ không nhìn điều xấu, mặt", "see-no-evil monkey", "embarrassed evil face cam dieu xau khi khong nhin mat"),
    em!("🪡", "embroidery", 7, "chỉ khâu, kim, may đo, thêu", "sewing needle", "embroidery needle sew chi khau kim may do theu"),
    em!("🦺", "emergency", 6, "an toàn, áo bảo hộ, cứu hộ, khẩn cấp", "safety vest", "emergency safety vest an toan ao bao ho cuu khan cap"),
    em!("💖", "emotion", 2, "bị kích thích, trái tim lấp lánh", "sparkling heart", "emotion 143 excited bi kich thich lap lanh trai tim"),
    em!("🔚", "end_arrow", 3, "mũi tên end", "end arrow", "end_arrow arrow end mui ten"),
    em!("🚒", "engine", 7, "động cơ, lửa, xe cứu hỏa, xe tải", "fire engine", "engine fire truck dong co lua xe cuu hoa tai"),
    em!("😡", "enraged_face", 1, "cơn thịnh nộ, điên, đỏ, mặt hờn dỗi, tức giận", "enraged face", "enraged_face anger angry enraged con thinh no dien do hon doi mat tuc gian"),
    em!("🎣", "entertainment", 5, "cần câu cá, giải trí, thể thao", "fishing pole", "entertainment fish fishing ca can cau giai tri the thao"),
    em!("🚫", "entry", 7, "bị cấm, không có, lối vào", "prohibited", "entry forbidden no bi cam khong co loi vao"),
    em!("🧧", "envelope", 6, "bao lì xì, chúc may mắn, hồng bao, quà tặng, tiền", "red envelope", "envelope gift good bao li xi chuc may man hong qua tang tien"),
    em!("📩", "envelope_with_arrow", 2, "email, phong bì với mũi tên, thư đi", "envelope with arrow", "envelope_with_arrow arrow communication down email mui ten phong bi voi thu di"),
    em!("😱", "epic", 1, "kinh sợ, mặt la hét kinh hãi, sợ hãi", "face screaming in fear", "epic face fear kinh so la het mat hai"),
    em!("🌋", "eruption", 4, "núi lửa, phun trào, thiên nhiên", "volcano", "eruption mountain nature nui lua phun trao thien nhien"),
    em!("🐑", "ewe", 7, "bồng bềnh, cái, cừu non, động vật, lông cừu, nông trại", "ewe", "ewe animal baa bong benh cai cuu non dong vat long nong trai"),
    em!("🤩", "excited", 6, "cười toét, mắt, mặt, ngôi sao, ngưỡng mộ", "star-struck", "excited eyes face cuoi toet mat ngoi sao nguong mo"),
    em!("⁉", "exclamation", 7, "chấm câu, dấu chấm than và dấu chấm hỏi", "exclamation question mark", "exclamation cham cau hoi than dau va"),
    em!("🙆", "exercise", 1, "cử chỉ, người ra hiệu đồng ý, ok, tay, thể dục", "person gesturing ok", "exercise gesture gesturing cu chi dong y nguoi ra hieu ok tay the duc"),
    em!("🔬", "experiment", 3, "dụng cụ, khoa học, kính hiển vi, kính hiển vị, thí nghiệm", "microscope", "experiment lab microscope dung cu khoa hoc kinh hien vi thi nghiem"),
    em!("😑", "expressionless_face", 1, "không diễn cảm, mặt vô cảm, thản nhiên", "expressionless face", "expressionless_face awkward dead expressionless khong dien cam mat vo than nhien"),
    em!("🧯", "extinguish", 6, "bình chữa cháy, cứu hỏa, dập tắt, lửa", "fire extinguisher", "extinguish extinguisher fire binh chua chay cuu hoa dap tat lua"),
    em!("🙄", "eyeroll", 1, "cái gì vậy, không quan tâm, mặt có mắt đu đưa, sao cũng được", "face with rolling eyes", "eyeroll eyes face cai gi vay du dua khong quan tam mat co sao cung duoc"),
    em!("👀", "eyes", 7, "đôi mắt, mặt", "eyes", "eyes body eye doi mat"),
    em!("🤧", "face", 6, "cúm, mặt hắt hơi, sức khỏe", "sneezing face", "face fever flu cum hat hoi mat suc khoe"),
    em!("😘", "face_blowing_a_kiss", 1, "mặt đang hôn gió", "face blowing a kiss", "face_blowing_a_kiss adorbs bae blowing hon mat dang gio"),
    em!("🤭", "face_with_hand_over_mouth", 6, "mặt với tay che miệng, tay che miệng cười, xin lỗi", "face with hand over mouth", "face_with_hand_over_mouth face giggle giggling mat voi tay che mieng cuoi xin loi"),
    em!("😷", "face_with_medical_mask", 1, "bác sĩ, lạnh, mặt đeo khẩu trang y tế, mặt nạ, ốm", "face with medical mask", "face_with_medical_mask cold dentist dermatologist bac si lanh mat deo khau trang y te na om"),
    em!("😤", "face_with_steam_from_nose", 1, "chiến thắng, hân hoan, không vui, mặt có mũi đang phì hơi, tức giận", "face with steam from nose", "face_with_steam_from_nose anger angry face chien thang han hoan khong vui mat co mui dang phi hoi tuc gian"),
    em!("🤒", "face_with_thermometer", 6, "mặt có miệng ngậm nhiệt kế, mệt, ốm", "face with thermometer", "face_with_thermometer face ill sick mat co mieng ngam nhiet ke met om"),
    em!("😛", "face_with_tongue", 1, "mặt lè lưỡi", "face with tongue", "face_with_tongue awesome cool face luoi mat le"),
    em!("😶", "face_without_mouth", 1, "ít nói, mặt không có miệng, yên lặng", "face without mouth", "face_without_mouth awkward blank expressionless it noi mat khong co mieng yen lang"),
    em!("🏭", "factory", 5, "nhà máy, tòa nhà", "factory", "factory building nha may toa"),
    em!("🧚", "fairy", 6, "cánh tiên, kỳ ảo, oberon, puck, thần thoại, thần tiên, titania", "fairy", "fairy fairytale fantasy canh tien ky ao oberon puck than thoai titania"),
    em!("🥙", "falafel", 6, "bánh mỳ dẹt, bánh mỳ gyro, bánh mỳ kẹp thịt, đồ ăn, falafel, nhồi", "stuffed flatbread", "falafel flatbread food banh my det gyro kep thit do an nhoi"),
    em!("🍂", "fallen_leaf", 5, "lá, rụng, thực vật", "fallen leaf", "fallen_leaf autumn fall fallen la rung thuc vat"),
    em!("🍁", "falling", 5, "lá cây, lá phong, rụng", "maple leaf", "falling leaf maple la cay phong rung"),
    em!("👪", "family", 2, "gia đình, trẻ em", "family", "family child gia dinh tre em"),
    em!("🧙", "fantasy", 6, "bà cốt, đạo sĩ, đồng cốt, kỳ ảo, pháp sư, phép thuật, phù thủy, thần chú, thầy phù thuỷ, triệu hồi", "mage", "fantasy mage magic ba cot dao si dong ky ao phap su phep thuat phu thuy than chu thay trieu hoi"),
    em!("🍟", "fast", 5, "đồ ăn nhanh, khoai tây chiên, kiểu pháp", "french fries", "fast food french do an nhanh khoai tay chien kieu phap"),
    em!("⏬", "fast_down_button", 7, "mũi tên kép, nút xuống nhanh", "fast down button", "fast_down_button arrow button double kep mui ten nut xuong nhanh"),
    em!("⏩", "fast_forward_button", 7, "mũi tên kép, nút tua đi nhanh, phía trước", "fast-forward button", "fast_forward_button arrow button double kep mui ten nhanh nut tua di phia truoc"),
    em!("⏪", "fast_reverse_button", 7, "mũi tên kép, nút tua lại nhanh", "fast reverse button", "fast_reverse_button arrow button double kep mui ten nut tua lai nhanh"),
    em!("⏫", "fast_up_button", 7, "mũi tên kép, nút lên nhanh", "fast up button", "fast_up_button arrow button double kep mui ten nut len nhanh"),
    em!("🪶", "feather", 7, "bộ lông, chuyến bay, lông chim, nhẹ", "feather", "feather bird flight bo long chim chuyen bay nhe"),
    em!("🐾", "feet", 7, "bàn chân, dấu chân móng vuốt", "paw prints", "feet paw paws ban chan dau mong vuot"),
    em!("♀", "female", 1, "ký hiệu nữ, phụ nữ", "female sign", "female sign woman ky hieu nu phu"),
    em!("🤺", "fencer", 6, "người đánh kiếm, người đấu kiếm", "person fencing", "fencer fencing person dau kiem nguoi danh"),
    em!("🎡", "ferris_wheel", 5, "bánh xe, công viên giải trí, vòng đu quay", "ferris wheel", "ferris_wheel amusement ferris park banh xe cong vien giai tri du quay vong"),
    em!("⛴", "ferry", 1, "hành khách, phà, thuyền", "ferry", "ferry boat passenger hanh khach pha thuyen"),
    em!("💁", "fetch", 2, "hất tóc, mách nước, mỉa mai, nghiêm túc, người ra hiệu trợ giúp, tay, thông tin, tươi tắn, vuốt tóc", "person tipping hand", "fetch flick flip giup hat toc mach nuoc mia mai nghiem tuc nguoi ra hieu tro tay thong tin tuoi tan vuot"),
    em!("🏑", "field_hockey", 5, "cây gậy, khúc côn cầu trên cỏ, quả bóng, sân, trò chơi", "field hockey", "field_hockey ball field game cay gay khuc con cau tren co qua bong san tro choi"),
    em!("📁", "file", 2, "thư mục tệp", "file folder", "file folder tep thu muc"),
    em!("◣", "filled", 7, "hình tam giác phía dưới bên trái đặc", "filled lower left triangle", "filled left lower hinh tam giac phia duoi ben trai dac"),
    em!("●", "filled_circle", 7, "chấm tròn, hình tròn", "filled circle", "filled_circle circle filled cham tron hinh"),
    em!("◆", "filled_diamond", 7, "hình kim cương đặc", "filled diamond", "filled_diamond diamond filled hinh kim cuong dac"),
    em!("▼", "filled_down_pointing_triangle", 7, "kín, mũi tên, tam giác hướng xuống", "filled down-pointing triangle", "filled_down_pointing_triangle arrow down down-pointing kin mui ten tam giac huong xuong"),
    em!("◄", "filled_left_pointing_pointer", 7, "con trỏ đặc hướng sang trái", "filled left-pointing pointer", "filled_left_pointing_pointer filled left-pointing pointer con tro dac huong sang trai"),
    em!("◂", "filled_left_pointing_small", 7, "hình tam giác nhỏ đặc hướng sang trái", "filled left-pointing small triangle", "filled_left_pointing_small filled left-pointing small hinh tam giac nho dac huong sang trai"),
    em!("◢", "filled_lower_right_triangle", 7, "hình tam giác phía dưới bên phải đặc", "filled lower right triangle", "filled_lower_right_triangle filled lower right hinh tam giac phia duoi ben phai dac"),
    em!("▰", "filled_parallelogram", 7, "hình bình hành đặc", "filled parallelogram", "filled_parallelogram filled parallelogram hinh binh hanh dac"),
    em!("▬", "filled_rectangle", 7, "hình chữ nhật đặc", "filled rectangle", "filled_rectangle filled rectangle hinh chu nhat dac"),
    em!("►", "filled_right_pointing_pointer", 7, "con trỏ đặc hướng sang phải", "filled right-pointing pointer", "filled_right_pointing_pointer filled pointer right-pointing con tro dac huong sang phai"),
    em!("▸", "filled_right_pointing_small", 7, "hình tam giác nhỏ đặc hướng sang phải", "filled right-pointing small triangle", "filled_right_pointing_small filled right-pointing small hinh tam giac nho dac huong sang phai"),
    em!("◙", "filled_square_containing_hollow", 7, "hình tròn rỗng ngược, hình vuông đặc chứa hình tròn rỗng", "filled square containing hollow circle", "filled_square_containing_hollow circle containing filled hinh tron rong nguoc vuong dac chua"),
    em!("▴", "filled_up_pointing_small", 7, "hình tam giác nhỏ đặc hướng lên", "filled up-pointing small triangle", "filled_up_pointing_small filled small triangle hinh tam giac nho dac huong len"),
    em!("▲", "filled_up_pointing_triangle", 7, "kín, mũi tên, tam giác hướng lên", "filled up-pointing triangle", "filled_up_pointing_triangle arrow filled triangle kin len mui ten tam giac huong"),
    em!("◤", "filled_upper_left_triangle", 7, "hình tam giác phía trên bên trái đặc", "filled upper left triangle", "filled_upper_left_triangle filled left triangle hinh tam giac phia tren ben trai dac"),
    em!("◥", "filled_upper_right_triangle", 7, "hình tam giác phía trên bên phải đặc", "filled upper right triangle", "filled_upper_right_triangle filled right triangle hinh tam giac phia tren ben phai dac"),
    em!("▮", "filled_vertical_rectangle", 7, "hình chữ nhật dọc đặc", "filled vertical rectangle", "filled_vertical_rectangle filled rectangle vertical hinh chu nhat doc dac"),
    em!("📽", "film_projector", 2, "máy chiếu phim, rạp chiếu phim, video", "film projector", "film_projector cinema film movie may chieu phim rap video"),
    em!("🖐", "finger", 3, "dừng, ngón tay, tay xòe ngón giơ lên", "hand with fingers splayed", "finger fingers hand dung ngon tay xoe gio len"),
    em!("🤟", "fingers", 6, "anh yêu em, ba ngón tay, cử chỉ yêu nhau", "love-you gesture", "fingers gesture hand anh yeu em ba ngon tay cu chi nhau"),
    em!("🔥", "fire", 3, "dụng cụ, ngọn lửa", "fire", "fire af burn dung cu lua ngon hot"),
    em!("🌓", "first", 4, "mặt trăng, phần tư, trăng thượng huyền", "first quarter moon", "first moon quarter mat trang phan tu thuong huyen"),
    em!("🌛", "first_quarter_moon_face", 4, "phần tư, trăng thượng huyền hình mặt người", "first quarter moon face", "first_quarter_moon_face face first moon mat phan tu trang thuong huyen hinh nguoi"),
    em!("🐟", "fish", 7, "cá, cung hoàng đạo, cung song ngư", "fish", "fish animal dinner ca cung hoang dao song ngu"),
    em!("🍥", "fish_cake_with_swirl", 5, "bánh cá có hình xoắn, bánh ngọt, xoáy", "fish cake with swirl", "fish_cake_with_swirl cake fish food banh ca co hinh xoan ngot xoay"),
    em!("🤛", "fist", 6, "hướng trái, nắm đấm hướng phía trái", "left-facing fist", "fist left-facing leftwards huong trai nam dam phia"),
    em!("✋", "five", 7, "bàn tay giơ lên, dừng lại", "raised hand", "five 5 hand ban tay gio len dung lai"),
    em!("🕔", "five_o_clock", 3, "00, 5, 5:00, đồng hồ, giờ, năm", "five o’clock", "five_o_clock 5 00 clock dong ho gio nam"),
    em!("🕠", "five_thirty", 3, "5, 5:30, đồng hồ, năm giờ ba mươi phút", "five-thirty", "five_thirty 30 5 ba muoi dong ho nam gio phut"),
    em!("⛳", "flag", 1, "cờ trong lỗ, gôn, thể thao", "flag in hole", "flag golf hole co trong lo gon the thao"),
    em!("🦩", "flamingo", 6, "hồng hạc, nhiệt đới, rực rỡ", "flamingo", "flamingo animal bird flamboyant hong hac nhiet doi ruc ro"),
    em!("🔦", "flashlight", 3, "ánh sáng, đèn pin, điện, dụng cụ", "flashlight", "flashlight electric light anh sang den pin dien dung cu"),
    em!("🪛", "flathead", 7, "bắt vít, đầu phẳng, dụng cụ, tua vít", "screwdriver", "flathead handy screw bat vit dau phang dung cu tua"),
    em!("🧄", "flavoring", 6, "gia vị, tỏi", "garlic", "flavoring garlic gia vi toi"),
    em!("⚜", "fleurdelis", 1, "hiệp sĩ, hoa bách hợp, hoa diên vĩ", "fleur-de-lis", "fleurdelis fleur-de-lis knights hiep si hoa bach hop dien vi"),
    em!("💾", "floppy_disk", 2, "đĩa, máy tính, mềm", "floppy disk", "floppy_disk computer disk floppy dia may tinh mem"),
    em!("🌺", "flower", 4, "hoa dâm bụt, thực vật", "hibiscus", "flower hibiscus plant hoa dam but thuc vat"),
    em!("🪀", "fluctuate", 7, "dao động, đồ chơi, yo-yo", "yo-yo", "fluctuate toy yo-yo dao dong do choi"),
    em!("🪰", "fly", 7, "bệnh, con ruồi, côn trùng, động vật, giòi, thối rữa", "fly", "fly animal disease benh con ruoi trung dong vat gioi thoi rua"),
    em!("🛸", "flying_saucer", 7, "đĩa bay, người ngoài hành tinh, ufo", "flying saucer", "flying_saucer aliens extra flying dia bay nguoi ngoai hanh tinh ufo"),
    em!("🌫", "fog", 4, "mây, sương mù, thời tiết", "fog", "fog cloud weather may suong mu thoi tiet"),
    em!("🌁", "foggy", 4, "có sương, thời tiết", "foggy", "foggy fog co suong thoi tiet"),
    em!("🥝", "food", 6, "hoa quả, quả kiwi, thức ăn", "kiwi fruit", "food fruit kiwi hoa qua thuc an"),
    em!("🙅", "forbidden", 1, "cấm, cử chỉ, không bao giờ, không cho phép, không đời nào, người ra hiệu phản đối, tay", "person gesturing no", "forbidden gesture hand cam cu chi khong bao gio cho phep doi nao nguoi ra hieu phan tay"),
    em!("♾", "forever", 1, "mãi mãi, toàn cầu, vô cực, vô tận", "infinity", "forever infinity unbounded mai toan cau vo cuc tan"),
    em!("🍽", "fork_and_knife_with_plate", 5, "dĩa và dao với đĩa, nấu nướng, nĩa", "fork and knife with plate", "fork_and_knife_with_plate cooking dinner eat dao dia va voi nau nuong nia"),
    em!("🤵", "formal", 6, "chú rể, người mặc bộ vest", "person in tuxedo", "formal person tuxedo bo vest chu re nguoi mac"),
    em!("⛲", "fountain", 1, "đài phun nước", "fountain", "fountain dai phun nuoc"),
    em!("🖋", "fountain_pen", 3, "bút, máy", "fountain pen", "fountain_pen fountain pen but may"),
    em!("🕓", "four_o_clock", 3, "00, 4, 4:00, bốn, đồng hồ, giờ", "four o’clock", "four_o_clock 4 00 clock bon dong ho gio"),
    em!("🕟", "four_thirty", 3, "4, 4:30, bốn giờ ba mươi phút, đồng hồ", "four-thirty", "four_thirty 30 4 ba muoi bon gio phut dong ho"),
    em!("🦊", "fox", 6, "cáo, động vật, mặt", "fox", "fox animal face cao dong vat mat"),
    em!("🖼", "framed_picture", 3, "bảo tàng, nghệ thuật, tranh trong khung", "framed picture", "framed_picture art frame framed bao tang khung nghe thuat tranh trong"),
    em!("🆓", "free_button", 7, "nút free", "free button", "free_button button free nut"),
    em!("🏊", "freestyle", 5, "ba môn phối hợp, bơi tự do, người bơi, người đàn ông bơi lội, thể thao, vận động viên bơi lội", "person swimming", "freestyle person sport ba mon phoi hop boi tu do nguoi dan ong loi the thao van dong vien"),
    em!("🍤", "fried", 5, "chiên, món sốt cá cua tôm, tôm hùm", "fried shrimp", "fried prawn shrimp chien mon sot ca cua tom hum"),
    em!("🐸", "frog", 7, "ếch, mặt", "frog", "frog animal face ech mat"),
    em!("🐥", "front_facing_baby_chick", 7, "chim, mặt trước gà con", "front-facing baby chick", "front_facing_baby_chick animal baby bird chim ga con mat truoc"),
    em!("☹", "frowning_face", 1, "mặt buồn, mặt cau mày", "frowning face", "frowning_face face frown frowning cau may mat buon"),
    em!("🍑", "fruit", 5, "đào, hoa quả", "peach", "fruit peach dao hoa qua"),
    em!("🗻", "fuji", 3, "núi phú sĩ", "mount fuji", "fuji mount mountain nui phu si"),
    em!("🌕", "full", 4, "mặt trăng, trăng tròn", "full moon", "full moon space mat trang tron"),
    em!("🌝", "full_moon_face", 4, "khuôn mặt trăng tròn, sáng", "full moon face", "full_moon_face bright face full khuon mat trang tron sang"),
    em!("🍄", "fungus", 5, "nấm, thực vật", "mushroom", "fungus mushroom toadstool nam thuc vat"),
    em!("🏒", "game", 5, "gậy, khúc côn cầu trên băng, trận đấu", "ice hockey", "game hockey ice bang gay khuc con cau tren tran dau"),
    em!("🌈", "gay", 4, "cầu vồng, chuyển giới, đồng tính, lưỡng tính, mưa, thời tiết, tự nhiên", "rainbow", "gay genderqueer glbt cau vong chuyen gioi dong tinh luong mua thoi tiet tu nhien"),
    em!("🪎", "gem", 7, "bạc, chiến lợi phẩm, đá quý, đồ trang sức, đồ vật có giá trị, giải thưởng, sự giàu có, tiền, vàng", "treasure chest", "gem gold jewels bac chien loi pham da quy do trang suc vat co gia tri giai thuong su giau tien vang"),
    em!("💎", "gem_stone", 2, "đá quý, đồ nữ trang, kim cương, viên ngọc", "gem stone", "gem_stone diamond engagement gem da quy do nu trang kim cuong vien ngoc"),
    em!("♊", "gemini", 1, "cung hoàng đạo, lá số tử vi, song sinh, song tử", "gemini", "gemini horoscope twins cung hoang dao la so tu vi song sinh"),
    em!("⬜", "geometric", 3, "hình học, hình vuông lớn màu trắng", "white large square", "geometric large square hinh hoc vuong lon mau trang"),
    em!("🙋", "gesture", 1, "chọn tôi đi, cử chỉ, giơ tay, nâng lên, người giơ cao tay, người vui vẻ giơ cao tay, ở bên này, tôi có thể giúp, tôi muốn hỏi", "person raising hand", "gesture hand here chon toi di cu chi gio tay nang len nguoi cao vui ve o ben nay co the giup muon hoi"),
    em!("🌖", "gibbous", 4, "mặt trăng, trăng khuyết cuối tháng", "waning gibbous moon", "gibbous moon space cuoi thang mat trang khuyet"),
    em!("🦰", "ginger", 6, "tóc đỏ, tóc màu cam đỏ, tóc màu đỏ", "red hair", "ginger hair red toc do mau cam"),
    em!("🫚", "ginger_root", 7, "bia, củ gừng, gia vị, rễ, sức khỏe, thảo mộc, tự nhiên", "ginger root", "ginger_root beer ginger health bia cu gung gia vi re suc khoe thao moc tu nhien"),
    em!("🦒", "giraffe", 6, "đốm, hươu cao cổ", "giraffe", "giraffe animal spots dom huou cao co"),
    em!("🔍", "glass", 3, "dụng cụ, kính phóng đại nghiêng sang trái, tìm kiếm", "magnifying glass tilted left", "glass lab left dung cu kinh phong dai nghieng sang trai tim kiem"),
    em!("👓", "glasses", 2, "đeo kính, mắt, quần áo", "glasses", "glasses clothing eye eyeglasses deo kinh mat quan ao"),
    em!("🌟", "glittery", 4, "chiếu sáng, ngôi sao lấp lánh, phát sáng", "glowing star", "glittery glow glowing chieu sang lap lanh ngoi sao phat"),
    em!("🧤", "gloves", 6, "găng tay", "gloves", "gloves hand gang tay"),
    em!("🥅", "goal", 6, "gôn, khung thành, lưới", "goal net", "goal net gon khung thanh luoi"),
    em!("🐐", "goat", 7, "cung hoàng đạo, cung ma kết, dê, động vật, nông trại, sữa", "goat", "goat animal capricorn farm cung hoang dao ma ket de dong vat nong trai sua"),
    em!("👺", "goblin", 2, "mặt, quái vật, sinh vật, truyện cổ tích, tưởng tượng, yêu tinh", "goblin", "goblin angry creature face mat quai vat sinh truyen co tich tuong yeu tinh"),
    em!("🦸", "good", 6, "người dơi, nữ anh hùng, siêu anh hùng, siêu năng lực, tốt", "superhero", "good hero superhero anh hung nguoi doi nu sieu nang luc tot"),
    em!("🪿", "goose", 7, "cầm điểu, chim, con gà, con ngỗng, con vịt, đàn ngỗng, động vật, kêu, khờ dại, ngây ngô", "goose", "goose animal bird duck cam dieu chim con ga ngong vit dan dong vat keu kho dai ngay ngo"),
    em!("🦍", "gorilla", 6, "động vật, khỉ đột", "gorilla", "gorilla animal dong vat khi dot"),
    em!("🎓", "graduation_cap", 5, "cái mũ, lễ kỷ niệm, mũ tốt nghiệp, quần áo", "graduation cap", "graduation_cap cap celebration clothing cai mu le ky niem tot nghiep quan ao"),
    em!("🦳", "gray", 6, "bạc, tóc, trắng, xám", "white hair", "gray hair old bac toc trang xam"),
    em!("🟩", "green", 7, "hình vuông màu xanh lá cây, ô vuông, xanh lục", "green square", "green square hinh vuong mau xanh la cay o luc"),
    em!("🍏", "green_apple", 5, "hoa quả, táo, xanh", "green apple", "green_apple apple fruit green hoa qua tao xanh"),
    em!("📗", "green_book", 2, "giáo dục, sách màu lục, thư viện, xanh lục", "green book", "green_book book education fantasy giao duc sach mau luc thu vien xanh"),
    em!("🟢", "green_circle", 7, "hình tròn màu xanh lá cây, vòng tròn, xanh lục", "green circle", "green_circle circle green hinh tron mau xanh la cay vong luc"),
    em!("💚", "green_heart", 2, "trái tim màu lục", "green heart", "green_heart 143 emotion green mau luc trai tim"),
    em!("🥗", "green_salad", 6, "salad rau xanh, thức ăn", "green salad", "green_salad food green salad rau xanh thuc an"),
    em!("🩶", "grey_heart", 7, "143, bạc, cảm xúc, đặc biệt, trái tim màu xám, xám đen, yêu", "grey heart", "grey_heart 143 emotion gray bac cam xuc dac biet trai tim mau xam den yeu"),
    em!("😺", "grinning_cat", 1, "con mèo, khuôn mặt, mặt mèo cười miệng há, mặt mèo cười tươi, mở ra, nụ cười", "grinning cat", "grinning_cat animal cat face con meo khuon mat cuoi mieng ha tuoi mo ra nu"),
    em!("😸", "grinning_cat_with_smiling_eyes", 1, "mặt mèo cười toét mắt cười, mặt mèo cười tươi với hai mắt híp lại", "grinning cat with smiling eyes", "grinning_cat_with_smiling_eyes animal cat eye cuoi toet mat meo tuoi voi hai hip lai"),
    em!("😅", "grinning_face_with_sweat", 1, "căng thẳng, chán nản, cười nhe răng, hào hứng, lạnh, lo lắng, mặt, miệng, mỉm cười, mở, mồ hôi", "grinning face with sweat", "grinning_face_with_sweat cold dejected excited cang thang chan nan cuoi nhe rang hao hung lanh lo lang mat mieng mim mo hoi"),
    em!("😆", "grinning_squinting_face", 1, "cười ngặt nghẽo, cười ngoác miệng, cười như được mùa, cười to, hài lòng, mặt cười miệng há mắt nhắm chặt", "grinning squinting face", "grinning_squinting_face closed eyes face cuoi ngat ngheo ngoac mieng nhu duoc mua to hai long mat ha nham chat"),
    em!("🫹", "grip", 7, "cầm, chỉ, đó, này, trái, trung lập", "leftwards thumb sign", "grip left neutral cam chi do nay trai trung lap"),
    em!("⛱", "ground", 1, "cái ô trên mặt đất, chiếc ô, mặt trời, mưa, nắng", "umbrella on ground", "ground rain sun cai o tren mat dat chiec troi mua nang"),
    em!("💗", "growing_heart", 2, "bị kích thích, lo lắng, nhịp tim, phát triển, trái tim lớn dần", "growing heart", "growing_heart 143 emotion excited bi kich thich lo lang nhip tim phat trien trai lon dan"),
    em!("🦮", "guide_dog", 6, "chó dẫn đường, hỗ trợ tiếp cận, khiếm thị, mù", "guide dog", "guide_dog accessibility animal blind cho dan duong ho tro tiep can khiem thi mu"),
    em!("🎸", "guitar", 5, "đàn ghi-ta, nhạc cụ", "guitar", "guitar instrument music dan ghi-ta nhac cu"),
    em!("🔫", "gun", 3, "dụng cụ, súng gắn, súng lục ổ quay, súng nước, vũ khí", "water pistol", "gun handgun pistol dung cu sung gan luc o quay nuoc vu khi"),
    em!("🕋", "hajj", 3, "kaaba, thuộc hồi giáo, tôn giáo", "kaaba", "hajj islam kaaba hoi giao thuoc ton"),
    em!("🔨", "hammer", 3, "búa, dụng cụ, sửa chữa", "hammer", "hammer home improvement bua dung cu sua chua"),
    em!("⚒", "hammer_and_pick", 1, "búa và búa chim, dụng cụ", "hammer and pick", "hammer_and_pick hammer pick tool bua chim va dung cu"),
    em!("🛠", "hammer_and_wrench", 7, "búa và cờ lê, chìa vặn, dụng cụ", "hammer and wrench", "hammer_and_wrench hammer spanner tool bua va co le chia van dung cu"),
    em!("🐹", "hamster", 7, "chuột hamster, mặt hamster, thú cưng", "hamster", "hamster animal face chuot mat thu cung"),
    em!("👐", "hand", 2, "hai bàn tay đang xòe, mở ra", "open hands", "hand hands hug hai ban tay dang xoe mo ra"),
    em!("👜", "handbag", 2, "mua sắm, quần áo, túi xách, ví", "handbag", "handbag bag clothes clothing mua sam quan ao tui xach vi"),
    em!("🫶", "hands", 7, "hai bàn tay tạo hình trái tim, yêu", "heart hands", "hands 3 heart hai ban tay tao hinh trai tim yeu"),
    em!("🪂", "hangglide", 7, "dù kéo, lượn, nhảy dù", "parachute", "hangglide hang-glide parachute parasail du keo luon nhay"),
    em!("🐣", "hatching_chick", 7, "ấp, gà con, gà mới nở", "hatching chick", "hatching_chick animal baby bird ap ga con moi no"),
    em!("☮", "healing", 1, "biểu tượng hòa bình", "peace symbol", "healing peace peaceful bieu tuong hoa binh"),
    em!("🙉", "hear_no_evil_monkey", 1, "cấm, khỉ không nghe điều xấu, mặt", "hear-no-evil monkey", "hear_no_evil_monkey animal ears evil cam dieu xau khi khong nghe mat"),
    em!("❤️", "heart", 7, "cảm xúc, tình yêu, trái tim màu đỏ", "red heart", "heart emotion love cam xuc tinh yeu trai tim mau do"),
    em!("❣", "heart_exclamation", 7, "cảm thán, chấm câu, dấu chấm than hình trái tim đậm", "heart exclamation", "heart_exclamation bang exclamation heart cam than cham cau dau hinh trai tim dam"),
    em!("😍", "heart_eyes", 1, "lãng mạn, mặt cười mắt hình trái tim, yêu", "smiling face with heart-eyes", "heart_eyes 143 bae eye cuoi lang man mat hinh trai tim yeu"),
    em!("♥", "heart_suit", 1, "bộ bài cơ, bộ cơ, trò chơi", "heart suit", "heart_suit card emotion game bai bo co tro choi"),
    em!("💘", "heart_with_arrow", 2, "thần tình yêu, trái tim với mũi tên", "heart with arrow", "heart_with_arrow 143 adorbs arrow mui ten than tinh yeu trai tim voi"),
    em!("💝", "heart_with_ribbon", 2, "lễ tình yêu, trái tim với ruy băng", "heart with ribbon", "heart_with_ribbon 143 anniversary emotion le tinh yeu ruy bang trai tim voi"),
    em!("➖", "heavy", 7, "-, −, dấu, toán, trừ", "minus", "heavy - dau toan tru"),
    em!("🦔", "hedgehog", 6, "có gai, nhím", "hedgehog", "hedgehog animal spiny co gai nhim"),
    em!("🌿", "herb", 4, "lá cây, thảo mộc", "herb", "herb leaf plant la cay thao moc"),
    em!("🔊", "high", 3, "âm lượng loa cao, lớn", "speaker high volume", "high loud music am luong loa cao lon"),
    em!("👠", "high_heeled_shoe", 2, "giày cao gót, gót chân, phụ nữ, quần áo", "high-heeled shoe", "high_heeled_shoe clothes clothing dress giay cao got chan phu nu quan ao"),
    em!("🚄", "highspeed", 7, "đường sắt, tàu cao tốc nhật bản, tàu hỏa, tốc độ", "high-speed train", "highspeed high-speed railway shinkansen duong sat tau cao toc nhat ban hoa do"),
    em!("🛣", "highway", 7, "đường cao tốc", "motorway", "highway motorway road duong cao toc"),
    em!("🕉", "hindu", 3, "hindu, om, tôn giáo", "om", "hindu om religion ton giao"),
    em!("🛕", "hindu_temple", 7, "đền, hin đu, hin-đu, hindu", "hindu temple", "hindu_temple hindu temple den hin du hin-du"),
    em!("🦛", "hippopotamus", 6, "động vật, hà mã", "hippopotamus", "hippopotamus animal hippo dong vat ha ma"),
    em!("🕳", "hole", 3, "lỗ", "hole", "hole lo"),
    em!("◅", "hollow", 7, "con trỏ rỗng hướng sang trái", "hollow left-pointing pointer", "hollow left-pointing pointer con tro rong huong sang trai"),
    em!("◦", "hollow_bullet", 7, "dấu đầu dòng rỗng", "hollow bullet", "hollow_bullet bullet hollow dau dong rong"),
    em!("○", "hollow_circle", 7, "chấm rỗng, hình tròn, vòng tròn", "hollow circle", "hollow_circle circle hollow ring cham rong hinh tron vong"),
    em!("◷", "hollow_circle_with_upper_right", 7, "hình tròn rỗng với góc phần tư phía trên bên phải", "hollow circle with upper right quadrant", "hollow_circle_with_upper_right circle hollow quadrant hinh tron rong voi goc phan tu phia tren ben phai"),
    em!("◇", "hollow_diamond", 7, "hình kim cương rỗng", "hollow diamond", "hollow_diamond diamond hollow hinh kim cuong rong"),
    em!("▿", "hollow_down_pointing_small", 7, "hình tam giác nhỏ rỗng hướng xuống", "hollow down-pointing small triangle", "hollow_down_pointing_small down-pointing hollow small hinh tam giac nho rong huong xuong"),
    em!("▽", "hollow_down_pointing_triangle", 7, "hình tam giác rỗng hướng xuống", "hollow down-pointing triangle", "hollow_down_pointing_triangle down-pointing hollow triangle hinh tam giac rong huong xuong"),
    em!("◃", "hollow_left_pointing_small", 7, "hình tam giác nhỏ rỗng hướng sang trái", "hollow left-pointing small triangle", "hollow_left_pointing_small hollow left-pointing small hinh tam giac nho rong huong sang trai"),
    em!("◁", "hollow_left_pointing_triangle", 7, "hình tam giác rỗng hướng sang trái", "hollow left-pointing triangle", "hollow_left_pointing_triangle hollow left-pointing triangle hinh tam giac rong huong sang trai"),
    em!("▭", "hollow_rectangle", 7, "hình chữ nhật rỗng", "hollow rectangle", "hollow_rectangle hollow rectangle hinh chu nhat rong"),
    em!("⭕", "hollow_red_circle", 3, "o, vòng tròn lớn đậm", "hollow red circle", "hollow_red_circle circle heavy hollow o vong tron lon dam"),
    em!("▻", "hollow_right_pointing_pointer", 7, "con trỏ rỗng hướng sang phải", "hollow right-pointing pointer", "hollow_right_pointing_pointer hollow pointer right-pointing con tro rong huong sang phai"),
    em!("▹", "hollow_right_pointing_small", 7, "hình tam giác nhỏ rỗng hướng sang phải", "hollow right-pointing small triangle", "hollow_right_pointing_small hollow right-pointing small hinh tam giac nho rong huong sang phai"),
    em!("▷", "hollow_right_pointing_triangle", 7, "hình tam giác rỗng hướng sang phải", "hollow right-pointing triangle", "hollow_right_pointing_triangle hollow right-pointing triangle hinh tam giac rong huong sang phai"),
    em!("◳", "hollow_square_upper_right", 7, "hình vuông rỗng góc phần tư phía trên bên phải", "hollow square upper right quadrant", "hollow_square_upper_right hollow quadrant right hinh vuong rong goc phan tu phia tren ben phai"),
    em!("▵", "hollow_up_pointing_small", 7, "hình tam giác nhỏ rỗng hướng lên", "hollow up-pointing small triangle", "hollow_up_pointing_small hollow small triangle hinh tam giac nho rong huong len"),
    em!("△", "hollow_up_pointing_triangle", 7, "hình tam giác rỗng hướng lên", "hollow up-pointing triangle", "hollow_up_pointing_triangle hollow triangle up-pointing hinh tam giac rong huong len"),
    em!("🛖", "home", 7, "lều tròn, nhà tròn, túp lều", "hut", "home house hut leu tron nha tup"),
    em!("🐝", "honeybee", 7, "con ong, côn trùng, động vật, mùa xuân, ong mật", "honeybee", "honeybee animal bee bumblebee con ong trung dong vat mua xuan mat"),
    em!("🪝", "hook", 7, "bắt, bẫy, cái móc, điểm bán hàng, đường cong", "hook", "hook catch crook curve bat bay cai moc diem ban hang duong cong"),
    em!("🚥", "horizontal", 7, "biển báo, đèn giao thông ngang", "horizontal traffic light", "horizontal intersection light bien bao den giao thong ngang"),
    em!("📯", "horn", 2, "bưu điện, kèn bưu chính", "postal horn", "horn post postal buu chinh dien ken"),
    em!("♌", "horoscope", 1, "cung hoàng đạo, lá số tử vi, sư tử", "leo", "horoscope leo lion cung hoang dao la so tu vi su"),
    em!("♏", "horoscope2", 1, "cung bọ cạp, cung hoàng đạo, lá số tử vi, thiên yết", "scorpio", "horoscope2 horoscope scorpio scorpion bo cap cung hoang dao la so tu vi thien yet"),
    em!("🐎", "horse", 7, "cưỡi ngựa, đua", "horse", "horse animal equestrian farm cuoi ngua dua"),
    em!("🐴", "horse_face", 7, "mặt, ngựa", "horse face", "horse_face animal dressage equine mat ngua"),
    em!("🏇", "horse_racing", 5, "cuộc đua, đua ngựa, người cưỡi ngựa đua", "horse racing", "horse_racing horse jockey racehorse cuoc dua ngua nguoi cuoi"),
    em!("🏥", "hospital", 5, "bác sĩ, bệnh viện, thuốc", "hospital", "hospital building doctor bac si benh vien thuoc"),
    em!("♨", "hot", 1, "hơi nước, suối nước nóng", "hot springs", "hot hotsprings springs hoi nuoc nong suoi"),
    em!("🌭", "hot_dog", 4, "bánh mì xúc xích", "hot dog", "hot_dog dog frankfurter hot banh mi xuc xich"),
    em!("🌶", "hot_pepper", 4, "nóng, quả ớt", "hot pepper", "hot_pepper hot pepper nong ot qua"),
    em!("🏨", "hotel", 5, "khách sạn, tòa nhà", "hotel", "hotel building khach san toa nha"),
    em!("⌛", "hourglass_done", 7, "bộ định thời, đồng hồ cát đã chảy hết, đồng hồ hẹn giờ", "hourglass done", "hourglass_done done hourglass sand bo dinh thoi cat dong ho da chay het hen gio"),
    em!("🏠", "house", 5, "ngôi nhà", "house", "house building country heart ngoi nha"),
    em!("🏡", "house_with_garden", 5, "ngôi nhà, nhà có vườn", "house with garden", "house_with_garden building country garden ngoi nha co vuon"),
    em!("🏘", "houses", 5, "những ngôi nhà", "houses", "houses house nhung ngoi nha"),
    em!("😯", "hushed_face", 1, "choáng váng, mặt làm thinh, ngạc nhiên", "hushed face", "hushed_face epic face hushed choang vang lam thinh mat ngac nhien"),
    em!("🧊", "ice", 6, "băng, lạnh, viên đá", "ice", "ice cold cube bang da lanh vien"),
    em!("🍨", "ice_cream", 5, "kem, món tráng miệng, ngọt", "ice cream", "ice_cream cream dessert food kem mon trang mieng ngot"),
    em!("⛸", "ice_skate", 1, "giày trượt băng", "ice skate", "ice_skate ice skate skating bang giay truot"),
    em!("🆔", "id_button", 7, "danh tính, nút id", "id button", "id_button button id identity danh tinh nut"),
    em!("🪪", "identification_card", 7, "bảo mật, căn cước công dân, cccd, chứng minh nhân dân, cmnd, giấy phép, thẻ nhận dạng", "identification card", "identification_card card credentials document bao mat can cuoc cong dan cccd chung minh nhan cmnd giay phep the dang"),
    em!("📥", "inbox_tray", 2, "hộp thư đến, khay thư đến, nhận", "inbox tray", "inbox_tray box email inbox hop thu den khay nhan"),
    em!("🫵", "index_pointing_at_the_viewer", 7, "bạn, ngón trỏ chỉ vào người xem", "index pointing at the viewer", "index_pointing_at_the_viewer at finger hand ban ngon tro chi vao nguoi xem"),
    em!("☝", "index_pointing_up", 1, "ngón tay, ngón trỏ chỉ lên trên", "index pointing up", "index_pointing_up finger hand index chi len ngon tay tro tren"),
    em!("🔏", "ink", 3, "khóa với bút, mực, ngòi bút, riêng tư", "locked with pen", "ink lock locked but khoa voi muc ngoi rieng tu"),
    em!("🔣", "input", 3, "〒♪&%, nhập biểu tượng", "input symbols", "input nhap bieu tuong"),
    em!("🔡", "input_latin_lowercase", 3, "abcd, nhập chữ thường la tinh", "input latin lowercase", "input_latin_lowercase abcd input latin chu thuong la tinh nhap"),
    em!("🔢", "input_numbers", 3, "1234, nhập, số", "input numbers", "input_numbers 1234 input numbers nhap so"),
    em!("🎹", "instrument", 5, "bàn phím, đàn piano, nhạc cụ, phím đàn", "musical keyboard", "instrument keyboard music ban phim dan piano nhac cu"),
    em!("◘", "inverse_bullet", 7, "dấu đầu dòng ngược", "inverse bullet", "inverse_bullet bullet inverse dau dong nguoc"),
    em!("☘", "irish", 1, "ai-len, cỏ ba lá, thực vật", "shamrock", "irish plant shamrock ai-len co ba la thuc vat"),
    em!("🕌", "islam", 3, "nhà thờ hồi giáo, thuộc hồi giáo, tôn giáo", "mosque", "islam masjid mosque hoi giao nha tho thuoc ton"),
    em!("🎃", "jack_o_lantern", 5, "đèn lồng bí ngô, halloween, lễ hội, lồng đèn bí ngô", "jack-o-lantern", "jack_o_lantern celebration halloween jack den long bi ngo le hoi"),
    em!("🗾", "japan", 3, "bản đồ nhật bản", "map of japan", "japan map ban do nhat"),
    em!("🏯", "japanese_castle", 5, "kiểu nhật, lâu đài nhật bản", "japanese castle", "japanese_castle building castle japanese kieu nhat lau dai ban"),
    em!("㊗", "japanese_congratulations_button", 7, "\"chúc mừng\" bằng tiếng nhật, chữ tượng hình, nút tiếng nhật “chúc mừng”", "japanese “congratulations” button", "japanese_congratulations_button button congratulations ideograph chuc mung bang tieng nhat chu tuong hinh nut"),
    em!("🈹", "japanese_discount_button", 7, "chữ tượng hình, nút tiếng nhật “giảm giá”", "japanese “discount” button", "japanese_discount_button button discount ideograph giam gia chu tuong hinh nut tieng nhat"),
    em!("🎎", "japanese_dolls", 5, "búp bê nhật bản, kiểu nhật bản, lễ hội, lễ kỷ niệm", "japanese dolls", "japanese_dolls celebration doll dolls bup be nhat ban kieu le hoi ky niem"),
    em!("🈚", "japanese_free_of_charge_button", 7, "chữ tượng hình, nút tiếng nhật “miễn phí”", "japanese “free of charge” button", "japanese_free_of_charge_button button charge free mien phi chu tuong hinh nut tieng nhat"),
    em!("🈁", "japanese_here_button", 7, "katakana, nút tiếng nhật “tại đây”", "japanese “here” button", "japanese_here_button button here japanese tai day katakana nut tieng nhat"),
    em!("🈷", "japanese_monthly_amount_button", 7, "chữ tượng hình, nút tiếng nhật “số tiền hàng tháng”", "japanese “monthly amount” button", "japanese_monthly_amount_button amount button ideograph so tien hang thang chu tuong hinh nut tieng nhat"),
    em!("🈵", "japanese_no_vacancy_button", 7, "chữ tượng hình, nút \"hết phòng\" bằng tiếng nhật, nút tiếng nhật “hết phòng”", "japanese “no vacancy” button", "japanese_no_vacancy_button button ideograph japanese het phong chu tuong hinh nut bang tieng nhat"),
    em!("🈶", "japanese_not_free_of_charge", 7, "chữ tượng hình, nút tiếng nhật “không miễn phí”", "japanese “not free of charge” button", "japanese_not_free_of_charge button charge free khong mien phi chu tuong hinh nut tieng nhat"),
    em!("🈴", "japanese_passing_grade_button", 7, "chữ tượng hình, nút tiếng nhật “vượt cấp”", "japanese “passing grade” button", "japanese_passing_grade_button button grade ideograph vuot cap chu tuong hinh nut tieng nhat"),
    em!("🏣", "japanese_post_office", 5, "bưu điện nhật bản, kiểu nhật", "japanese post office", "japanese_post_office building japanese office buu dien nhat ban kieu"),
    em!("🈲", "japanese_prohibited_button", 7, "chữ tượng hình, nút tiếng nhật “bị cấm”", "japanese “prohibited” button", "japanese_prohibited_button button ideograph japanese bi cam chu tuong hinh nut tieng nhat"),
    em!("🈯", "japanese_reserved_button", 7, "chữ tượng hình, nút tiếng nhật “đặt trước”", "japanese “reserved” button", "japanese_reserved_button button ideograph japanese dat truoc chu tuong hinh nut tieng nhat"),
    em!("㊙", "japanese_secret_button", 7, "chữ tượng hình, nút \"bí mật\" tiếng nhật, nút tiếng nhật “bí mật”", "japanese “secret” button", "japanese_secret_button button ideograph japanese bi mat chu tuong hinh nut tieng nhat"),
    em!("🈂", "japanese_service_charge_button", 7, "katakana, nút tiếng nhật “phí dịch vụ”", "japanese “service charge” button", "japanese_service_charge_button button charge japanese phi dich vu katakana nut tieng nhat"),
    em!("🈳", "japanese_vacancy_button", 7, "chữ tượng hình, nút tiếng nhật “còn trống”", "japanese “vacancy” button", "japanese_vacancy_button button ideograph japanese con trong chu tuong hinh nut tieng nhat"),
    em!("👖", "jeans", 2, "quần áo, quần bò, quần dài", "jeans", "jeans blue casual clothes quan ao bo dai"),
    em!("🪼", "jellyfish", 7, "bỏng, chích, động vật, không xương sống, ối, sinh vật biển, sinh vật phù du, sứa, thủy sinh, xúc tu", "jellyfish", "jellyfish animal aquarium burn bien bong chich dong vat khong xuong song oi sinh phu du sua thuy xuc tu"),
    em!("🕍", "jew", 3, "đền, giáo đường do thái, người do thái, tôn giáo", "synagogue", "jew jewish judaism den do thai giao duong nguoi ton"),
    em!("🃏", "joker", 7, "lá bài, quân phăng teo, trò chơi", "joker", "joker card game la bai quan phang teo tro choi"),
    em!("😂", "joy", 1, "cười chảy nước mắt, hài thật, mặt cười với nước mắt vui sướng, vui đấy", "face with tears of joy", "joy crying face feels cuoi chay nuoc mat hai that voi vui suong day haha lol"),
    em!("🕹", "joystick", 3, "cần điều khiển, trò chơi điện tử", "joystick", "joystick game video can dieu khien tro choi dien tu"),
    em!("🦘", "kangaroo", 6, "australia, chuột túi con, nhảy, thú có túi", "kangaroo", "kangaroo animal joey jump australia chuot tui con nhay thu co"),
    em!("🎤", "karaoke", 5, "âm thanh, hát, karaoke, micrô, nhạc", "microphone", "karaoke mic microphone am thanh hat micro nhac"),
    em!("🔑", "key", 3, "chìa khóa, mật khẩu", "key", "key keys lock chia khoa mat khau"),
    em!("⌨", "keyboard", 7, "bàn phím, máy tính", "keyboard", "keyboard computer ban phim may tinh"),
    em!("🛴", "kick", 7, "đẩy, xe hẩy", "kick scooter", "kick scooter day xe hay"),
    em!("💏", "kiss", 2, "cặp đôi, hẹn hò, nụ hôn, yêu", "kiss", "kiss anniversary babe bae cap doi hen ho nu hon yeu"),
    em!("😽", "kissing_cat", 1, "con mèo, khuôn mặt, mặt mèo hôn mắt nhắm", "kissing cat", "kissing_cat animal cat closed con meo hon khuon mat nham"),
    em!("🪁", "kite", 7, "bay lên, bay lượn, diều", "kite", "kite fly soar bay len luon dieu"),
    em!("🧎", "kneel", 6, "đang quỳ, người quỳ, quỳ gối", "person kneeling", "kneel kneeling knees dang quy nguoi goi"),
    em!("🐨", "koala", 7, "con gấu, động vật, gấu túi, koala, úc", "koala", "koala animal australia bear con gau dong vat tui uc"),
    em!("🥼", "lab_coat", 6, "áo phòng thí nghiệm, bác sĩ, nhà khoa học", "lab coat", "lab_coat clothes coat doctor ao phong thi nghiem bac si nha khoa hoc"),
    em!("🏷", "label", 5, "nhãn", "label", "label tag nhan"),
    em!("🥍", "lacrosse", 6, "bóng vợt, gậy, gôn, thể thao", "lacrosse", "lacrosse ball goal bong vot gay gon the thao"),
    em!("🪜", "ladder", 7, "bậc thang, leo trèo, nấc", "ladder", "ladder climb rung bac thang leo treo nac"),
    em!("🐞", "lady_beetle", 7, "bọ cánh cứng, con bọ rùa, côn trùng, thiên nhiên", "lady beetle", "lady_beetle animal beetle garden bo canh cung rua con trung thien nhien"),
    em!("💻", "laptop", 2, "cá nhân, máy tính xách tay, pc", "laptop", "laptop computer office ca nhan may tinh xach tay pc"),
    em!("🔷", "large_blue_diamond", 3, "hình học, hình thoi lớn màu lam", "large blue diamond", "large_blue_diamond blue diamond geometric hinh hoc thoi lon mau lam"),
    em!("◯", "large_hollow_circle", 7, "chấm rỗng lớn, hình tròn, vòng tròn", "large hollow circle", "large_hollow_circle circle hollow large cham rong lon hinh tron vong"),
    em!("🔶", "large_orange_diamond", 3, "hình học, hình thoi lớn màu cam", "large orange diamond", "large_orange_diamond diamond geometric large hinh hoc thoi lon mau cam"),
    em!("🌗", "last", 4, "mặt trăng, phần tư, trăng hạ huyền", "last quarter moon", "last moon quarter mat trang phan tu ha huyen"),
    em!("⏮", "last_track_button", 7, "cảnh trước, mũi tên, nút bài cuối cùng, nút bài trước, tam giác", "last track button", "last_track_button arrow button last bai truoc canh mui ten nut cuoi cung tam giac"),
    em!("🦥", "lazy", 6, "chậm, con lười, đủng đỉnh", "sloth", "lazy sloth slow cham con luoi dung dinh"),
    em!("🍃", "leaf_fluttering_in_wind", 5, "lá cây, lá rung rinh trong gió, thổi", "leaf fluttering in wind", "leaf_fluttering_in_wind blow flutter fluttering gio la cay rung rinh trong thoi"),
    em!("📒", "ledger", 2, "sổ cái, sổ ghi chép", "ledger", "ledger notebook so cai ghi chep"),
    em!("⬅", "left_arrow", 3, "chiều hướng, chính, hướng tây, mũi tên trái", "left arrow", "left_arrow arrow cardinal direction chieu huong chinh tay mui ten trai"),
    em!("↪", "left_arrow_curving_right", 3, "mũi tên trái cong sang phải", "left arrow curving right", "left_arrow_curving_right arrow curving left mui ten trai cong sang phai"),
    em!("◖", "left_half_filled_circle", 7, "nửa hình tròn bên trái đặc", "left half filled circle", "left_half_filled_circle circle filled half nua hinh tron ben trai dac"),
    em!("↔", "left_right_arrow", 3, "mũi tên hai chiều, mũi tên hai hướng, mũi tên trái phải", "left-right arrow", "left_right_arrow arrow left-right mui ten hai chieu huong trai phai"),
    em!("🗨", "left_speech_bubble", 3, "bài diễn văn, bong bóng lời nói trái, thoại", "left speech bubble", "left_speech_bubble balloon bubble dialog bai dien van bong loi noi trai thoai"),
    em!("↤", "leftwards_arrow_from_bar", 3, "mũi tên trái từ thanh", "leftwards arrow from bar", "leftwards_arrow_from_bar arrow bar from mui ten trai tu thanh"),
    em!("↚", "leftwards_arrow_stroke", 3, "mũi tên trái có dấu gạch chéo", "leftwards arrow stroke", "leftwards_arrow_stroke arrow leftwards stroke mui ten trai co dau gach cheo"),
    em!("↢", "leftwards_arrow_tail", 3, "mũi tên trái có đuôi", "leftwards arrow tail", "leftwards_arrow_tail arrow leftwards tail mui ten trai co duoi"),
    em!("🫲", "leftwards_hand", 7, "bàn tay hướng sang bên trái, sang trái", "leftwards hand", "leftwards_hand hand handshake hold ban tay huong sang ben trai"),
    em!("↞", "leftwards_two_headed_arrow", 3, "mũi tên trái hai đầu", "leftwards two headed arrow", "leftwards_two_headed_arrow arrow headed leftwards mui ten trai hai dau"),
    em!("↜", "leftwards_wave_arrow", 3, "mũi tên sóng trái", "leftwards wave arrow", "leftwards_wave_arrow arrow leftwards wave mui ten song trai"),
    em!("🐆", "leopard", 7, "báo hoa mai, con báo, động vật ăn thịt", "leopard", "leopard animal big cat bao hoa mai con dong vat an thit"),
    em!("🎚", "level", 5, "nhạc, thanh trượt mức", "level slider", "level music slider muc nhac thanh truot"),
    em!("🗽", "liberty", 3, "bức tượng, new, ny, nyc, tượng nữ thần tự do", "statue of liberty", "liberty new buc tuong ny nyc tu do nu than"),
    em!("🏻", "light", 5, "loại 1–2, màu da sáng", "light skin tone", "light 1 2 skin loai mau da sang"),
    em!("🚈", "light_rail", 7, "đường sắt, tàu điện nhẹ, xe cộ", "light rail", "light_rail arrived light monorail duong sat tau dien nhe xe co"),
    em!("🖇", "link", 3, "kẹp giấy được nối", "linked paperclips", "link linked paperclip kep giay duoc noi"),
    em!("🔗", "link2", 3, "mắt xích", "link", "link2 link links mat xich"),
    em!("🦎", "lizard", 6, "bò sát, động vật, thằn lằn", "lizard", "lizard animal reptile bo sat dong vat than lan"),
    em!("🦞", "lobster", 6, "càng, động vật, hải sản, tôm hùm, xúp tôm cua", "lobster", "lobster animal bisque claws cang dong vat hai san tom hum xup cua"),
    em!("📍", "location", 2, "đinh ghim hình tròn", "round pushpin", "location map pin dinh ghim hinh tron"),
    em!("🔒", "locked", 3, "đóng, khóa, riêng tư", "locked", "locked closed lock dong khoa rieng tu"),
    em!("🪵", "log", 7, "gỗ xẻ, khúc gỗ", "wood", "log lumber timber go xe khuc"),
    em!("🍭", "lollipop", 5, "kẹo mút, món tráng miệng, ngọt", "lollipop", "lollipop candy dessert food keo mut mon trang mieng ngot"),
    em!("🏩", "love_hotel", 5, "khách sạn tình yêu", "love hotel", "love_hotel building hotel love khach san tinh yeu"),
    em!("💌", "love_letter", 2, "lá thư, thư tình, trái tim, yêu", "love letter", "love_letter heart letter love la thu tinh trai tim yeu"),
    em!("🔈", "low", 3, "âm lượng loa thấp, âm thanh, nhẹ, nhỏ", "speaker low volume", "low soft sound am luong loa thap thanh nhe nho"),
    em!("🪫", "low_battery", 7, "điện tử, năng lượng thấp, pin yếu", "low battery", "low_battery battery drained electronic dien tu nang luong thap pin yeu"),
    em!("◡", "lower_half_circle", 7, "nửa hình tròn dưới", "lower half circle", "lower_half_circle circle half lower nua hinh tron duoi"),
    em!("◞", "lower_right_quadrant_circular", 7, "cung tròn góc phần tư phía dưới bên phải", "lower right quadrant circular arc", "lower_right_quadrant_circular arc circular lower cung tron goc phan tu phia duoi ben phai"),
    em!("◊", "lozenge", 7, "hình quả trám, hình thoi, kim cương", "lozenge", "lozenge diamond rhombus hinh qua tram thoi kim cuong"),
    em!("🛷", "luge", 7, "đi xe trượt tuyết", "sled", "luge sled sledge di xe truot tuyet"),
    em!("🧳", "luggage", 6, "đóng gói, du lịch, hành lý, vali kéo", "luggage", "luggage bag packing dong goi du lich hanh ly vali keo"),
    em!("🤥", "lying_face", 6, "mặt nói dối, pinocchio", "lying face", "lying_face face liar lie mat noi doi pinocchio"),
    em!("✨", "magic", 7, "ánh lấp lánh, kỳ diệu, ngôi sao", "sparkles", "magic sparkle anh lap lanh ky dieu ngoi sao"),
    em!("🪄", "magic_wand", 7, "gậy thần, ma thuật, thầy phù thủy", "magic wand", "magic_wand magic magician wand gay than ma thuat phu thuy thay"),
    em!("🔎", "magnifying_glass_tilted_right", 3, "dụng cụ, kính lúp nghiêng sang phải, kính phóng đại nghiêng sang phải, tìm kiếm", "magnifying glass tilted right", "magnifying_glass_tilted_right contact glass lab dung cu kinh lup nghieng sang phai phong dai tim kiem"),
    em!("🀄", "mahjong_red_dragon", 7, "mạt chược rồng đỏ, trò chơi", "mahjong red dragon", "mahjong_red_dragon dragon game mahjong do mat chuoc rong tro choi"),
    em!("📮", "mail", 2, "hòm thư, hộp thư", "postbox", "mail mailbox postbox hom thu hop"),
    em!("🪞", "makeup", 7, "gương phản xạ, phản ánh, phản chiếu, trang điểm", "mirror", "makeup mirror reflection guong phan xa anh chieu trang diem"),
    em!("♂", "male", 1, "đàn ông, ký hiệu nam", "male sign", "male man sign dan ong ky hieu nam"),
    em!("🦣", "mammoth", 6, "có lông, động vật, lớn, ngà, tuyệt chủng, voi ma mút", "mammoth", "mammoth animal extinction large co long dong vat lon nga tuyet chung voi ma mut"),
    em!("👨", "man", 2, "đàn ông, người lớn", "man", "man adult bro dan ong nguoi lon"),
    em!("👞", "man_s_shoe", 2, "đàn ông, giày nam, quần áo", "man’s shoe", "man_s_shoe brown clothes clothing dan ong giay nam quan ao"),
    em!("🥭", "mango", 6, "nhiệt đới, trái cây, xoài", "mango", "mango food fruit nhiet doi trai cay xoai"),
    em!("🕰", "mantelpiece_clock", 3, "đồng hồ để bàn, thời gian", "mantelpiece clock", "mantelpiece_clock clock mantelpiece time dong ho de ban thoi gian"),
    em!("🦽", "manual_wheelchair", 6, "hỗ trợ tiếp cận, trợ năng, xe lăn tay", "manual wheelchair", "manual_wheelchair accessibility manual wheelchair ho tro tiep can nang xe lan tay"),
    em!("🗺", "map", 3, "bản đồ thế giới", "world map", "map world ban do the gioi"),
    em!("🫍", "marine", 7, "biển, cá voi, đại dương", "orca", "marine ocean whale bien ca voi dai duong"),
    em!("❔", "mark", 7, "chấm câu, dấu chấm hỏi màu trắng, dấu hỏi, mờ", "white question mark", "mark outlined cham cau dau hoi mau trang mo"),
    em!("🧉", "mate", 6, "đồ uống, trà nhựa ruồi", "mate", "mate drink do uong tra nhua ruoi"),
    em!("🍖", "meat_on_bone", 5, "thịt bám xương", "meat on bone", "meat_on_bone bone meat thit bam xuong"),
    em!("🦾", "mechanical_arm", 6, "cánh tay giả, hỗ trợ tiếp cận", "mechanical arm", "mechanical_arm accessibility arm mechanical canh tay gia ho tro tiep can"),
    em!("🦿", "mechanical_leg", 6, "chân giả, hỗ trợ tiếp cận", "mechanical leg", "mechanical_leg accessibility leg mechanical chan gia ho tro tiep can"),
    em!("🏽", "medium", 5, "loại 4, màu da trung bình", "medium skin tone", "medium 4 skin loai mau da trung binh"),
    em!("🏾", "mediumdark", 5, "loại 5, màu da tối trung bình", "medium-dark skin tone", "mediumdark 5 medium-dark skin loai mau da toi trung binh"),
    em!("🏼", "mediumlight", 5, "loại 3, màu da sáng trung bình", "medium-light skin tone", "mediumlight 3 medium-light skin loai mau da sang trung binh"),
    em!("📝", "memo", 2, "bút chì, sổ ghi nhớ", "memo", "memo communication media but chi so ghi nho"),
    em!("👬", "men_holding_hands", 2, "cặp đôi đồng tính nam, cặp song sinh, hai người đàn ông nắm tay nhau, hoàng đạo, song tử", "men holding hands", "men_holding_hands bae bestie bff cap doi dong tinh nam song sinh hai nguoi dan ong tay nhau hoang dao tu"),
    em!("🚹", "men_s_room", 7, "nhà vệ sinh nam, phòng vệ sinh, wc", "men’s room", "men_s_room bathroom lavatory man nam nha ve sinh phong wc"),
    em!("🧜", "merperson", 6, "chàng tiên cá, công chúa cá, đinh ba, nàng tiên cá, người cá, sinh vật biển, thần thoại, truyện cổ tích", "merperson", "merperson creature fairytale folklore chang tien ca cong chua dinh ba nang nguoi sinh vat bien than thoai truyen co tich"),
    em!("🪋", "meteor", 7, "đá, không gian, ngôi sao, rơi, sao băng, tận thế, trọng lực", "meteor", "meteor apocalypse falling fireball da khong gian ngoi sao roi bang tan the trong luc"),
    em!("🚇", "metro", 7, "di chuyển, tàu điện ngầm", "metro", "metro subway travel di chuyen tau dien ngam"),
    em!("🌮", "mexican", 4, "bánh mexico, bánh taco", "taco", "mexican taco banh mexico"),
    em!("🎙", "mic", 5, "micrô phòng thu âm, nhạc", "studio microphone", "mic microphone music micro phong thu am nhac"),
    em!("🖕", "middle_finger", 3, "ngón giữa, ngón tay", "middle finger", "middle_finger finger hand middle ngon giua tay"),
    em!("🌌", "milky", 4, "dải ngân hà, vũ trụ", "milky way", "milky space way dai ngan ha vu tru"),
    em!("🚐", "minibus", 7, "xe buýt nhỏ, xe cộ", "minibus", "minibus bus drive xe buyt nho co"),
    em!("🪩", "mirror_ball", 7, "buổi tiệc, disco, khiêu vũ, long lanh, quả cầu gương, sàn nhảy", "mirror ball", "mirror_ball ball dance disco buoi tiec khieu vu long lanh qua cau guong san nhay"),
    em!("🗿", "moai", 3, "bức tượng, khuôn mặt, tượng moai, tượng moyai", "moai", "moai face moyai buc tuong khuon mat"),
    em!("📱", "mobile_phone", 2, "điện thoại di động", "mobile phone", "mobile_phone cell communication mobile di dong dien thoai"),
    em!("📴", "mobile_phone_off", 2, "tắt điện thoại di động", "mobile phone off", "mobile_phone_off cell mobile off di dong dien thoai tat"),
    em!("📲", "mobile_phone_with_arrow", 2, "điện thoại di động có mũi tên, gọi, nhận", "mobile phone with arrow", "mobile_phone_with_arrow arrow build call di dong dien thoai co mui ten goi nhan"),
    em!("💰", "money_bag", 2, "đô la, tiền, túi", "money bag", "money_bag bag bank bet do la tien tui"),
    em!("🤑", "money_mouth_face", 6, "mặt có tiền ở miệng", "money-mouth face", "money_mouth_face face money money-mouth mat co tien o mieng"),
    em!("💸", "money_with_wings", 2, "bay, đô la, tiền có cánh, tiền giấy", "money with wings", "money_with_wings bank banknote bill bay canh do la tien co giay"),
    em!("🐒", "monkey", 7, "con khỉ, động vật, quả chuối", "monkey", "monkey animal banana chuoi con khi dong vat qua"),
    em!("🐵", "monkey_face", 7, "động vật, khỉ, khuôn mặt, quả chuối", "monkey face", "monkey_face animal banana face dong vat khi khuon mat qua chuoi"),
    em!("🚝", "monorail", 7, "đường một ray, xe cộ", "monorail", "monorail vehicle duong mot ray xe co"),
    em!("🎑", "moon_viewing_ceremony", 5, "lễ kỷ niệm, lễ ngắm trăng, mặt trăng", "moon viewing ceremony", "moon_viewing_ceremony celebration ceremony moon ky niem le ngam trang mat"),
    em!("🌄", "morning", 4, "bình minh trên núi, buổi sáng, mặt trời", "sunrise over mountains", "morning mountains over binh minh tren nui buoi sang mat troi"),
    em!("🛵", "motor", 7, "mô tơ, xe tay ga", "motor scooter", "motor scooter mo to xe tay ga"),
    em!("🛥", "motor_boat", 7, "thuyền máy", "motor boat", "motor_boat boat motor motorboat thuyen may"),
    em!("🏍", "motorcycle", 5, "đua xe, xe máy", "motorcycle", "motorcycle racing dua xe may"),
    em!("🦼", "motorized_wheelchair", 6, "hỗ trợ tiếp cận, trợ năng, xe lăn tự động", "motorized wheelchair", "motorized_wheelchair accessibility motorized wheelchair ho tro tiep can nang xe lan tu dong"),
    em!("⛰", "mountain", 1, "núi", "mountain", "mountain nui"),
    em!("🚞", "mountain_railway", 7, "đường ray leo núi, đường sắt, toa xe", "mountain railway", "mountain_railway car mountain railway duong ray leo nui sat toa xe"),
    em!("🐁", "mouse", 7, "chuột, động vật", "mouse", "mouse animal animals chuot dong vat"),
    em!("🐭", "mouse_face", 7, "chuột, động vật, mặt", "mouse face", "mouse_face animal face mouse chuot dong vat mat"),
    em!("👄", "mouth", 7, "cơ thể, hôn, làm đẹp, miệng, môi", "mouth", "mouth beauty body kiss co the hon lam dep mieng moi"),
    em!("🤶", "mrs_claus", 6, "bà già noel, mẹ giáng sinh", "mrs. claus", "mrs_claus celebration christmas claus ba gia noel giang sinh me"),
    em!("🎶", "music", 5, "các nốt nhạc", "musical notes", "music musical note cac not nhac"),
    em!("🎵", "musical_note", 5, "nốt nhạc", "musical note", "musical_note music musical note nhac not"),
    em!("🎼", "musical_score", 5, "bản nhạc, khuông nhạc", "musical score", "musical_score music musical note ban nhac khuong"),
    em!("🔇", "mute", 3, "cái loa, im lặng, không ồn ào, tắt loa, tắt tiếng", "muted speaker", "mute muted quiet cai loa im lang khong on ao tat tieng"),
    em!("💅", "nail_polish", 2, "chăm sóc, đánh bóng, làm móng tay, mỹ phẩm, sơn móng tay", "nail polish", "nail_polish bored care cosmetics cham soc danh bong lam mong tay my pham son"),
    em!("🏞", "national", 5, "công viên quốc gia", "national park", "national park cong vien quoc gia"),
    em!("🌊", "nature", 4, "đại dương, nước, sóng", "water wave", "nature ocean surf dai duong nuoc song"),
    em!("🤢", "nauseated_face", 6, "mặt buồn nôn, nôn mửa", "nauseated face", "nauseated_face face gross nasty buon non mat mua"),
    em!("🧿", "nazar_amulet", 6, "bùa may mắn nazar, hạt, mắt ác, mê hoặc, nhìn", "nazar amulet", "nazar_amulet amulet bead blue bua may man nazar hat mat ac me hoac nhin"),
    em!("👔", "necktie", 2, "áo sơ mi, cà vạt, quần áo, trang trọng", "necktie", "necktie clothing employed ao so mi ca vat quan trang trong"),
    em!("🧵", "needle", 6, "kim, may, ổng chỉ, sợi chỉ, xâu", "thread", "needle sewing spool kim may ong chi soi xau"),
    em!("🪺", "nest_with_eggs", 7, "làm tổ, tổ có trứng", "nest with eggs", "nest_with_eggs bird branch egg lam to co trung"),
    em!("🆕", "new_button", 7, "mới, nút new", "new button", "new_button button new moi nut"),
    em!("🌑", "new_moon", 4, "bóng tối, mặt trăng, trăng non", "new moon", "new_moon dark moon new bong toi mat trang non"),
    em!("🌚", "new_moon_face", 4, "mặt trăng non", "new moon face", "new_moon_face face moon new mat trang non"),
    em!("🗞", "news", 3, "báo giấy, tạp chí, tờ báo được cuộn tròn", "rolled-up newspaper", "news newspaper paper bao giay cuon tap chi to duoc tron"),
    em!("📰", "newspaper", 2, "báo, tạp chí, tin tức", "newspaper", "newspaper communication news bao tap chi tin tuc"),
    em!("⏭", "next_track_button", 7, "cảnh tiếp theo, mũi tên, nút bài tiếp theo, tam giác", "next track button", "next_track_button arrow button next bai tiep theo canh mui ten nut tam giac"),
    em!("🆖", "ng_button", 7, "nút ng", "ng button", "ng_button button ng nut"),
    em!("🌃", "night", 4, "đêm có sao", "night with stars", "night star stars dem co sao"),
    em!("🕘", "nine_o_clock", 3, "00, 9, 9:00, chín, đồng hồ, giờ", "nine o’clock", "nine_o_clock 9 00 clock chin dong ho gio"),
    em!("🕤", "nine_thirty", 3, "9, 9:30, chín giờ ba mươi phút, đồng hồ", "nine-thirty", "nine_thirty 30 9 ba muoi chin gio phut dong ho"),
    em!("🚯", "no_littering", 7, "bị cấm, bị nghiêm cấm, cấm xả rác, không", "no littering", "no_littering forbidden litter littering bi cam nghiem xa rac khong"),
    em!("📵", "no_mobile_phones", 2, "cấm điện thoại di động, không", "no mobile phones", "no_mobile_phones cell forbidden mobile cam dien thoai di dong khong"),
    em!("🚷", "no_pedestrians", 7, "cấm người đi bộ, không cho phép, không có", "no pedestrians", "no_pedestrians forbidden no not cam nguoi di bo khong cho phep co"),
    em!("🚭", "no_smoking", 7, "bị cấm, bị nghiêm cấm, cấm hút thuốc, không", "no smoking", "no_smoking forbidden no not bi cam nghiem hut thuoc khong"),
    em!("👃", "nose", 7, "cơ thể, mũi", "nose", "nose body noses co the mui"),
    em!("🗒", "note", 3, "sổ ghi chú gáy xoắn", "spiral notepad", "note notepad pad gay xoan ghi chu so"),
    em!("📓", "notebook", 2, "sổ ghi chép", "notebook", "notebook so ghi chep"),
    em!("📔", "notebook_with_decorative_cover", 2, "sách, sổ ghi chép có bìa trang trí", "notebook with decorative cover", "notebook_with_decorative_cover book cover decorated bia sach so ghi chep co trang tri"),
    em!("🛑", "octagonal", 7, "bát giác, ký hiệu dừng", "stop sign", "octagonal sign stop bat giac dung ky hieu"),
    em!("🐙", "octopus", 7, "bạch tuộc, đại dương, động vật, sinh vật", "octopus", "octopus animal creature ocean bach tuoc dai duong dong vat sinh"),
    em!("🍢", "oden", 5, "hải sản, kẹp, món oden, que, xiên", "oden", "oden food kebab hai san kep mon que xien"),
    em!("🏢", "office_building", 5, "công việc, dạng lập phương, thành phố, tòa nhà, văn phòng", "office building", "office_building building city cubical cong viec dang lap phuong thanh pho toa nha van phong"),
    em!("🛢", "oil_drum", 7, "dầu, thùng", "oil drum", "oil_drum drum oil dau thung"),
    em!("👌", "ok", 7, "bàn tay làm dấu ok, chắc chắn rồi, được, ok nha, tuyệt", "ok hand", "ok awesome bet dope ban tay lam dau chac chan roi duoc nha tuyet"),
    em!("🆗", "ok_button", 7, "nút ok", "ok button", "ok_button button ok okay nut"),
    em!("📼", "old", 2, "băng, vhs, video", "videocassette", "old school tape bang vhs video"),
    em!("🗝", "old_key", 3, "chìa khóa cũ, đầu mối", "old key", "old_key clue key lock chia khoa cu dau moi"),
    em!("👵", "old_woman", 2, "cụ bà, già, người lớn, phụ nữ", "old woman", "old_woman adult elderly grandma cu ba gia nguoi lon phu nu"),
    em!("🧓", "older_person", 6, "già, giới tính không xác định, giới tính trung lập, người lớn tuổi", "older person", "older_person adult elderly grandparent gia gioi tinh khong xac dinh trung lap nguoi lon tuoi"),
    em!("🫒", "olive", 7, "ôliu, thức ăn", "olive", "olive food oliu thuc an"),
    em!("🔛", "on_arrow", 3, "dấu, mũi tên on!, on", "on! arrow", "on_arrow arrow mark on dau mui ten"),
    em!("🚍", "oncoming_bus", 7, "xe buýt đang tới", "oncoming bus", "oncoming_bus bus cars oncoming dang toi xe buyt"),
    em!("🚔", "oncoming_police_car", 7, "xe cảnh sát đang tới, xe hơi", "oncoming police car", "oncoming_police_car car oncoming police canh sat dang toi xe hoi"),
    em!("🚖", "oncoming_taxi", 7, "taxi đang tới, xe cộ", "oncoming taxi", "oncoming_taxi cab cabbie cars taxi dang toi xe co"),
    em!("🕐", "one_o_clock", 3, "00, 1, 1:00, đồng hồ, giờ, một", "one o’clock", "one_o_clock 1 00 clock dong ho gio mot"),
    em!("🩱", "one_piece_swimsuit", 7, "áo tắm một mảnh, bộ áo tắm", "one-piece swimsuit", "one_piece_swimsuit bathing one-piece suit ao tam mot manh bo"),
    em!("🕜", "one_thirty", 3, "1, 1:30, đồng hồ, một giờ ba mươi phút", "one-thirty", "one_thirty 1 30 ba muoi dong ho mot gio phut"),
    em!("🧅", "onion", 6, "gia vị, hành", "onion", "onion flavoring gia vi hanh"),
    em!("📖", "open_book", 2, "sách đang mở", "open book", "open_book book education fantasy mo sach dang"),
    em!("📂", "open_file_folder", 2, "thư mục tệp mở", "open file folder", "open_file_folder file folder open mo tep thu muc"),
    em!("📭", "open_mailbox_with_lowered_flag", 2, "hòm thư, hộp thư được mở với lá cờ nằm ngang", "open mailbox with lowered flag", "open_mailbox_with_lowered_flag flag lowered mail hom thu hop duoc mo voi la co nam ngang"),
    em!("📬", "open_mailbox_with_raised_flag", 2, "hòm thư, hộp thư được mở với lá cờ đứng", "open mailbox with raised flag", "open_mailbox_with_raised_flag flag mail mailbox hom thu hop duoc mo voi la co dung"),
    em!("💿", "optical_disk", 2, "cd, đĩa, máy tính, quang", "optical disk", "optical_disk blu-ray cd computer dia may tinh quang"),
    em!("🟧", "orange", 7, "da cam, hình vuông màu cam, ô vuông", "orange square", "orange square da cam hinh vuong mau o"),
    em!("📙", "orange_book", 2, "sách màu cam", "orange book", "orange_book book education fantasy mau cam sach"),
    em!("🟠", "orange_circle", 7, "da cam, hình tròn màu cam, vòng tròn", "orange circle", "orange_circle circle orange da cam hinh tron mau vong"),
    em!("🧡", "orange_heart", 6, "trái tim màu cam", "orange heart", "orange_heart 143 heart orange mau cam trai tim"),
    em!("🦧", "orangutan", 6, "động vật, đười ươi, vượn người", "orangutan", "orangutan animal ape monkey dong vat duoi uoi vuon nguoi"),
    em!("🦦", "otter", 6, "bắt cá, nghịch ngợm, rái cá", "otter", "otter animal fishing bat ca nghich ngom rai"),
    em!("📤", "outbox_tray", 2, "đã gửi, hộp thư đi, khay thư đi", "outbox tray", "outbox_tray box email letter da gui hop thu di khay"),
    em!("🦉", "owl", 6, "chim, cú, động vật, khôn ngoan", "owl", "owl animal bird ornithology chim cu dong vat khon ngoan"),
    em!("🐂", "ox", 7, "bò đực, bò mộng, cung hoàng đạo, cung kim ngưu", "ox", "ox animal animals bull bo duc mong cung hoang dao kim nguu"),
    em!("🦪", "oyster", 6, "hàu, lặn, ngọc trai", "oyster", "oyster diving pearl hau lan ngoc trai"),
    em!("📦", "package", 2, "bưu kiện, gói, hộp", "package", "package box communication delivery buu kien goi hop"),
    em!("📃", "page_with_curl", 2, "tài liệu, trang bị quăn", "page with curl", "page_with_curl curl document page quan tai lieu trang bi"),
    em!("📟", "pager", 2, "máy nhắn tin", "pager", "pager communication may nhan tin"),
    em!("🖌", "paintbrush", 3, "cọ vẽ tranh, tranh vẽ", "paintbrush", "paintbrush painting co ve tranh"),
    em!("🌴", "palm_tree", 4, "cây cọ", "palm tree", "palm_tree beach palm plant cay co"),
    em!("🥞", "pancakes", 6, "bánh kếp, thức ăn", "pancakes", "pancakes breakfast crepe food banh kep thuc an"),
    em!("🐼", "panda", 7, "mặt gấu trúc", "panda", "panda animal bamboo face gau truc mat"),
    em!("🧻", "paper", 6, "cuộn giấy, giấy toilet, giấy vệ sinh", "roll of paper", "paper roll toilet cuon giay ve sinh"),
    em!("📎", "paperclip", 2, "kẹp giấy", "paperclip", "paperclip kep giay"),
    em!("🦜", "parrot", 6, "chim, con vẹt, cướp biển, nói chuyện", "parrot", "parrot animal bird ornithology chim con vet cuop bien noi chuyen"),
    em!("🎉", "party", 5, "lễ kỷ niệm, pháo bông sinh nhật, pháo giấy buổi tiệc", "party popper", "party awesome birthday celebrate buoi tiec le ky niem phao bong sinh nhat giay tada chucmung"),
    em!("🥳", "partying_face", 6, "buổi tiệc, hào hứng, lễ kỷ niệm, mặt tiệc tùng, mũ, sinh nhật, sừng", "partying face", "partying_face bday birthday celebrate buoi tiec hao hung le ky niem mat tung mu sinh nhat sung"),
    em!("🛳", "passenger", 7, "hành khách, tàu chở khách, tàu thủy", "passenger ship", "passenger ship hanh khach tau cho thuy"),
    em!("🛂", "passport_control", 7, "kiểm soát hộ chiếu", "passport control", "passport_control control passport ho chieu kiem soat"),
    em!("⏸", "pause_button", 7, "dọc, kép, nút tạm dừng, thanh", "pause button", "pause_button bar button double doc kep nut tam dung thanh"),
    em!("🦚", "peacock", 6, "chim, con công, công mái, phô trương, tự hào", "peacock", "peacock animal bird colorful chim con cong mai pho truong tu hao"),
    em!("🥜", "peanuts", 6, "đậu phộng, quả hạch, rau củ, thức ăn", "peanuts", "peanuts food nut peanut dau phong qua hach rau cu thuc an"),
    em!("🍐", "pear", 5, "hoa quả, lê", "pear", "pear fruit hoa qua le"),
    em!("✏", "pencil", 7, "bút chì, văn phòng phẩm", "pencil", "pencil but chi van phong pham"),
    em!("🐧", "penguin", 7, "chim cánh cụt, động vật, nam cực", "penguin", "penguin animal antarctica bird chim canh cut dong vat nam cuc"),
    em!("😔", "pensive_face", 1, "mặt trầm ngâm, thất vọng", "pensive face", "pensive_face awful bored dejected mat tram ngam that vong"),
    em!("🧑", "person", 6, "giới tính chung, giới tính không xác định, người lớn", "person", "person adult gioi tinh chung khong xac dinh nguoi lon"),
    em!("🚴", "person_biking", 7, "người đạp xe, người đi xe đạp, thể thao, vận động viên đua xe đạp", "person biking", "person_biking bicycle bicyclist bike dap xe nguoi di the thao van dong vien dua"),
    em!("🤦", "person_facepalming", 6, "hoài nghi, không tin nổi, lại nữa rồi, lòng bàn tay, người dùng tay che mặt, người lấy tay che mặt, tức giận", "person facepalming", "person_facepalming again bewilder disbelief hoai nghi khong tin noi lai nua roi long ban tay mat nguoi dung che lay tuc gian"),
    em!("🙍", "person_frowning", 1, "bực tức, buồn bã, cử chỉ, khó chịu, không vui, người đang cau mày, thất vọng", "person frowning", "person_frowning annoyed disappointed disgruntled buc tuc buon ba cau may cu chi kho chiu khong vui nguoi dang that vong"),
    em!("💆", "person_getting_massage", 2, "đau đầu, mát xa, người được xoa bóp mặt, thẩm mĩ viện, thư giãn, trị liệu", "person getting massage", "person_getting_massage face getting headache dau mat xa nguoi duoc xoa bop tham mi vien thu gian tri lieu"),
    em!("🏌", "person_golfing", 5, "bóng golf, gạt bóng, người chơi golf, người chơi gôn, pga, quả bóng, sân tập gôn", "person golfing", "person_golfing ball birdie caddy bong golf gat gon nguoi choi pga qua san tap"),
    em!("🛌", "person_in_bed", 7, "chợp mắt, khách sạn, mệt mỏi, ngủ ngoan nhé, người trên giường, say giấc", "person in bed", "person_in_bed bed bedtime good chop mat khach san met moi ngu ngoan nhe nguoi tren giuong say giac"),
    em!("🧘", "person_in_lotus_position", 6, "an lạc, bắt chéo chân, người ngồi kiết già, người ở tư thế hoa sen, thanh bình, thiền, thư giãn, yoga, yogi", "person in lotus position", "person_in_lotus_position cross legged legs an lac bat cheo chan nguoi ngoi kiet gia o tu the hoa sen thanh binh thien thu gian yoga yogi"),
    em!("🕴", "person_in_suit_levitating", 3, "bộ đồ, kinh doanh, người đàn ông mặc vest đang bay lên", "person in suit levitating", "person_in_suit_levitating business levitating person bo do dan ong kinh doanh nguoi mac vest dang bay len"),
    em!("🚵", "person_mountain_biking", 7, "người đạp xe, người đi xe đạp leo núi, thể thao, vận động viên đua xe đạp", "person mountain biking", "person_mountain_biking bicycle bicyclist bike nguoi dap xe di leo nui the thao van dong vien dua"),
    em!("🤽", "person_playing_water_polo", 6, "bơi lội, người chơi bóng dưới nước, người chơi bóng nước, thể thao dưới nước", "person playing water polo", "person_playing_water_polo person playing polo boi loi bong nguoi choi duoi nuoc the thao"),
    em!("🚣", "person_rowing_boat", 7, "bè, câu cá, hồ, người chèo thuyền, sông, thuyền có mái chèo, xuồng", "person rowing boat", "person_rowing_boat boat canoe cruise be cau ca ho nguoi cheo thuyen song co mai xuong"),
    em!("🏃", "person_running", 5, "chạy bộ, chạy đua maratông, chạy nhanh, đang đến, người chạy, tốc độ, vội vã", "person running", "person_running fast hurry marathon chay bo dua maratong nhanh dang den nguoi toc do voi va"),
    em!("🧍", "person_standing", 6, "đang đứng, người đứng", "person standing", "person_standing person stand standing dang dung nguoi"),
    em!("🏄", "person_surfing", 5, "bãi biển, người lướt sóng, thể thao, vận động viên lướt sóng", "person surfing", "person_surfing beach ocean person bai bien luot song nguoi the thao van dong vien"),
    em!("🛀", "person_taking_bath", 7, "bồn tắm, người đang tắm bồn", "person taking bath", "person_taking_bath bath bathtub person bon tam nguoi dang"),
    em!("👳", "person_wearing_turban", 2, "khăn turban, người đội khăn xếp", "person wearing turban", "person_wearing_turban person turban wearing khan xep nguoi doi"),
    em!("🫅", "person_with_crown", 7, "cao quý, hoàng gia, người đội vương miện, quân vương, vương giả", "person with crown", "person_with_crown crown monarch noble cao quy hoang gia nguoi doi vuong mien quan"),
    em!("👰", "person_with_veil", 2, "cô dâu với khăn voan, cưới, mạng che mặt, người đội khăn voan", "person with veil", "person_with_veil person veil wedding co dau voi khan voan cuoi mang che mat nguoi doi"),
    em!("☎", "phone", 1, "điện thoại bàn", "telephone", "phone telephone dien thoai ban"),
    em!("🪅", "pi_ata", 7, "buổi tiệc, kẹo, lễ hội, lễ kỷ niệm, người mexico, pinata, piñata", "piñata", "pi_ata candy celebrate celebration buoi tiec keo ky niem le hoi nguoi mexico pinata piñata"),
    em!("⛏", "pick", 1, "búa chim, dụng cụ, khai mỏ", "pick", "pick hammer mining bua chim dung cu khai mo"),
    em!("🛻", "pickup_truck", 7, "nhận hàng, ô tô, vận tải, xe bán tải, xe tải", "pickup truck", "pickup_truck automobile car flatbed nhan hang o to van tai xe ban"),
    em!("🥧", "pie", 6, "bí đỏ, bột nhào, miếng bánh, nhồi bánh, táo, thịt, trái cây", "pie", "pie apple filling fruit banh bi do bot nhao mieng nhoi tao thit trai cay"),
    em!("🐖", "pig", 7, "động vật, lợn nái, thịt lợn, thịt xông khói, trang trại", "pig", "pig animal bacon farm dong vat lon nai thit xong khoi trang trai"),
    em!("🐷", "pig_face", 7, "động vật, mặt lợn, thịt lợn, thịt xông khói, trang trại", "pig face", "pig_face animal bacon face dong vat lon mat thit xong khoi trang trai"),
    em!("🐽", "pig_nose", 7, "động vật, mặt, mõm lợn, mũi, ngửi, trang trại", "pig nose", "pig_nose animal face farm dong vat lon mat mom mui ngui trang trai"),
    em!("🤌", "pinched_fingers", 6, "cái gì, cử chỉ tay, kiên nhẫn, mỉa mai, ngón tay khum lại, thẩm vấn, thư giãn", "pinched fingers", "pinched_fingers fingers gesture hand cai gi cu chi tay khum lai kien nhan mia mai ngon tham van thu gian"),
    em!("🏓", "ping_pong", 5, "bóng bàn, gậy, quả bóng, trò chơi, vợt đánh bóng", "ping pong", "ping_pong ball bat game bong ban gay qua tro choi vot danh"),
    em!("♓", "pisces", 1, "con cá, cung hoàng đạo, lá số tử vi, song ngư", "pisces", "pisces fish horoscope con ca cung hoang dao la so tu vi song ngu"),
    em!("🍕", "pizza", 5, "bánh pizza, lát, phô mai", "pizza", "pizza cheese food hungry banh lat pho mai"),
    em!("🪧", "placard", 7, "bảng hiệu, biển hiệu, cọc, phản đối, thẻ, thể hiện, thông báo", "placard", "placard card demonstration notice bang hieu bien coc phan doi the hien thong bao"),
    em!("🛐", "place", 7, "nơi thờ phụng, tôn giáo, tôn sùng", "place of worship", "place pray religion noi tho phung ton giao sung"),
    em!("🪐", "planet", 7, "hành tinh có vành đai bao quanh, sao thổ, thần nông, thổ tinh", "ringed planet", "planet ringed saturn hanh tinh co vanh dai bao quanh sao tho than nong"),
    em!("🏵", "plant", 5, "nơ hoa hồng, thực vật", "rosette", "plant rosette no hoa hong thuc vat"),
    em!("▶", "play_button", 7, "bên phải, mũi tên, nút phát, tam giác", "play button", "play_button arrow button play ben phai mui ten nut phat tam giac"),
    em!("⏯", "play_or_pause_button", 7, "bên phải, mũi tên, nút phát hoặc tạm dừng, tam giác", "play or pause button", "play_or_pause_button arrow button pause ben phai mui ten nut phat hoac tam dung giac"),
    em!("🛝", "playground_slide", 7, "cầu trượt, khu vui chơi", "playground slide", "playground_slide amusement park play cau truot choi khu vui"),
    em!("🪠", "plunger", 7, "dụng cụ thông tắc, hút, lực cốc, nhà vệ sinh, thợ sửa ống nước", "plunger", "plunger cup force plumber dung cu thong tac hut luc coc nha ve sinh tho sua ong nuoc"),
    em!("➕", "plus", 7, "+, cộng, dấu, toán", "plus", "plus + cong dau toan"),
    em!("🐩", "poodle", 7, "chó xù, cún, động vật", "poodle", "poodle animal dog fluffy cho xu cun dong vat"),
    em!("🍿", "popcorn", 5, "bỏng ngô, phim", "popcorn", "popcorn corn movie pop bong ngo phim"),
    em!("🏤", "post_office", 5, "bưu điện, kiểu châu âu", "post office", "post_office building european office buu dien kieu chau au"),
    em!("🍲", "pot_of_food", 5, "hầm, nồi thức ăn, súp", "pot of food", "pot_of_food food pot soup ham noi thuc an sup"),
    em!("🥔", "potato", 6, "khoai tây, thức ăn, thực vật", "potato", "potato food vegetable khoai tay thuc an vat"),
    em!("🍗", "poultry_leg", 5, "chân, đói, đùi gà, gà tây, gia cầm, xương", "poultry leg", "poultry_leg bone chicken drumstick chan doi dui ga tay gia cam xuong"),
    em!("💷", "pound_banknote", 2, "hoá đơn, tiền giấy bảng, tiền tệ", "pound banknote", "pound_banknote bank banknote bill bang hoa don tien giay te"),
    em!("😾", "pouting_cat", 1, "mặt mèo hờn dỗi", "pouting cat", "pouting_cat animal cat face hon doi mat meo"),
    em!("🙏", "pray", 1, "cảm ơn, cầu nguyện, chắp tay, hỏi, làm ơn", "folded hands", "pray appreciate ask beg cam on cau nguyen chap tay hoi lam camon thanks ty"),
    em!("🤰", "pregnant", 6, "người phụ nữ có thai, phụ nữ mang thai", "pregnant woman", "pregnant woman mang thai nguoi phu nu co"),
    em!("🫄", "pregnant_person", 7, "bụng bầu, căng phồng, có thai, người mang bầu, no đủ", "pregnant person", "pregnant_person belly bloated full bung bau cang phong co thai nguoi mang no du"),
    em!("🤴", "prince", 6, "cổ tích, giả tưởng, hoàng gia, hoàng tử, vua, vương miện", "prince", "prince crown fairy fairytale co tich gia tuong hoang tu vua vuong mien"),
    em!("👸", "princess", 2, "cổ tích, công chúa, giả tưởng, hoàng gia, hoàng hậu, vương miện", "princess", "princess crown fairy fairytale co tich cong chua gia tuong hoang hau vuong mien"),
    em!("🖨", "printer", 3, "máy in, máy tính", "printer", "printer computer may in tinh"),
    em!("🟪", "purple", 7, "hình vuông màu tím, màu tía, ô vuông", "purple square", "purple square hinh vuong mau tim tia o"),
    em!("🟣", "purple_circle", 7, "hình tròn màu tím, tía, vòng tròn", "purple circle", "purple_circle circle purple hinh tron mau tim tia vong"),
    em!("🧩", "puzzle_piece", 6, "đầu mối, ghép vào nhau, mảnh, trò ghép hình", "puzzle piece", "puzzle_piece clue interlocking jigsaw dau moi ghep hinh vao nhau manh tro"),
    em!("🐇", "rabbit", 7, "con thỏ, động vật, thú cưng", "rabbit", "rabbit animal bunny pet con tho dong vat thu cung"),
    em!("🐰", "rabbit_face", 7, "con thỏ, động vật, mặt, thú cưng", "rabbit face", "rabbit_face animal bunny face con tho dong vat mat thu cung"),
    em!("🦝", "raccoon", 6, "động vật, gấu trúc, tinh nghịch, tò mò", "raccoon", "raccoon animal curious dong vat gau truc tinh nghich to mo"),
    em!("🏎", "racing_car", 5, "đua xe, xe đua", "racing car", "racing_car car racing zoom dua xe"),
    em!("📻", "radio", 2, "radio, video", "radio", "radio entertainment tbt video"),
    em!("🔘", "radio_button", 3, "hình học, nút, radio", "radio button", "radio_button button geometric radio hinh hoc nut"),
    em!("☢", "radioactive", 1, "ký hiệu, phóng xạ", "radioactive", "radioactive sign ky hieu phong xa"),
    em!("🚉", "railway", 7, "đường sắt, ga tàu, tàu hỏa", "station", "railway station train duong sat ga tau hoa"),
    em!("🚃", "railway_car", 7, "đường sắt, tàu điện, tàu hỏa, toa tàu, xe hơi", "railway car", "railway_car car electric railway dien duong sat tau hoa toa xe hoi"),
    em!("🛤", "railway_track", 7, "đường ray, tàu hỏa", "railway track", "railway_track railway track train duong ray tau hoa"),
    em!("🙌", "raising_hands", 1, "cử chỉ, hai bàn tay giơ lên, hoan hô, lễ kỷ niệm, nâng lên", "raising hands", "raising_hands celebration gesture hand cu chi hai ban tay gio len hoan ho le ky niem nang"),
    em!("🍜", "ramen", 5, "bát, đũa, mỳ ramen, nóng hổi, phở, súp, thức ăn", "steaming bowl", "ramen bowl chopsticks food bat dua my nong hoi pho sup thuc an"),
    em!("🐀", "rat", 7, "chuột cống, động vật", "rat", "rat animal chuot cong dong vat"),
    em!("🪒", "razor", 7, "dao cạo râu, sắc", "razor", "razor sharp shave cao rau dao sac"),
    em!("⏺", "record_button", 7, "ghi lại, hình tròn, nút ghi", "record button", "record_button button circle record ghi lai hinh tron nut"),
    em!("♻", "recycle", 1, "biểu tượng tái chế", "recycling symbol", "recycle recycling symbol bieu tuong tai che"),
    em!("🔴", "red_circle", 3, "hình học, hình tròn màu đỏ", "red circle", "red_circle circle geometric red do hinh hoc tron mau"),
    em!("❗", "red_exclamation_mark", 7, "!, cảm thán, dấu chấm than đỏ", "red exclamation mark", "red_exclamation_mark bang exclamation cam than cham dau do"),
    em!("❤", "red_heart", 7, "cảm xúc, tình yêu, trái tim màu đỏ", "red heart", "red_heart emotion heart love cam xuc tinh yeu trai tim mau do"),
    em!("🏮", "red_paper_lantern", 5, "đèn lồng giấy màu đỏ, quán bar", "red paper lantern", "red_paper_lantern bar lantern light den long giay mau do quan"),
    em!("❓", "red_question_mark", 7, "chấm câu, dấu chấm hỏi", "red question mark", "red_question_mark mark punctuation cham cau dau hoi"),
    em!("🟥", "red_square", 7, "hình vuông màu đỏ, ô vuông", "red square", "red_square card penalty red hinh vuong mau do o"),
    em!("🔺", "red_triangle_pointed_up", 3, "hình học, tam giác màu đỏ trỏ lên trên", "red triangle pointed up", "red_triangle_pointed_up geometric pointed red hinh hoc mau do tam giac tro len tren"),
    em!("⛩", "religion", 1, "đền thờ nhật bản, thần đạo, tôn giáo", "shinto shrine", "religion shinto shrine den tho nhat ban than dao ton giao"),
    em!("🎗", "reminder_ribbon", 5, "lễ kỷ niệm, lời nhắc, ruy băng nhắc nhở", "reminder ribbon", "reminder_ribbon celebration reminder ribbon le ky niem loi nhac ruy bang nho"),
    em!("🔁", "repeat_button", 3, "chiều kim đồng hồ, mũi tên, nút lặp lại", "repeat button", "repeat_button arrow button clockwise chieu kim dong ho lap lai mui ten nut"),
    em!("🔂", "repeat_single_button", 3, "chiều kim đồng hồ, mũi tên, nút lặp lại một lần", "repeat single button", "repeat_single_button arrow button clockwise chieu kim dong ho mot lan mui ten nut lap lai"),
    em!("⛑", "rescue_worker_s_helmet", 1, "cái mũ, chữ thập, khuôn mặt, mũ bảo hiểm của lính cứu hộ, nón bảo hộ", "rescue worker’s helmet", "rescue_worker_s_helmet aid cross face cai mu chu thap cuu khuon mat bao hiem cua linh ho non"),
    em!("🚻", "restroom", 7, "nhà vệ sinh, phòng vệ sinh, wc", "restroom", "restroom bathroom lavatory nha ve sinh phong wc"),
    em!("◀", "reverse_button", 7, "mũi tên, nút tua lại, tam giác, trái", "reverse button", "reverse_button arrow button left mui ten nut tua lai tam giac trai"),
    em!("🦏", "rhinoceros", 6, "động vật, tê giác", "rhinoceros", "rhinoceros animal dong vat te giac"),
    em!("🎀", "ribbon", 5, "lễ kỷ niệm, ruy băng", "ribbon", "ribbon celebration le ky niem ruy bang"),
    em!("🍙", "rice_ball", 5, "cơm nắm, nhật bản", "rice ball", "rice_ball ball food japanese com nam nhat ban"),
    em!("➡", "right_arrow", 7, "chính, đông, hướng, mũi tên phải", "right arrow", "right_arrow arrow cardinal direction chinh dong huong mui ten phai"),
    em!("⤵", "right_arrow_curving_down", 7, "mũi tên phải cong xuống", "right arrow curving down", "right_arrow_curving_down arrow curving down mui ten phai cong xuong"),
    em!("↩", "right_arrow_curving_left", 3, "mũi tên phải cong sang trái", "right arrow curving left", "right_arrow_curving_left arrow curving left mui ten phai cong sang trai"),
    em!("⤴", "right_arrow_curving_up", 7, "mũi tên phải cong lên", "right arrow curving up", "right_arrow_curving_up arrow curving right mui ten phai cong len"),
    em!("🤜", "right_facing_fist", 6, "hướng phải, nắm đấm hướng sang phải", "right-facing fist", "right_facing_fist fist right-facing rightwards huong phai nam dam sang"),
    em!("◗", "right_half_filled_circle", 7, "nửa hình tròn bên phải đặc", "right half filled circle", "right_half_filled_circle circle filled half nua hinh tron ben phai dac"),
    em!("↦", "rightwards_arrow_from_bar", 3, "mũi tên phải từ thanh", "rightwards arrow from bar", "rightwards_arrow_from_bar arrow bar from mui ten phai tu thanh"),
    em!("↛", "rightwards_arrow_stroke", 3, "mũi tên phải có dấu gạch chéo", "rightwards arrow stroke", "rightwards_arrow_stroke arrow rightwards stroke mui ten phai co dau gach cheo"),
    em!("↣", "rightwards_arrow_tail", 3, "mũi tên phải có đuôi", "rightwards arrow tail", "rightwards_arrow_tail arrow rightwards tail mui ten phai co duoi"),
    em!("🫱", "rightwards_hand", 7, "bàn tay hướng sang bên phải, sang phải", "rightwards hand", "rightwards_hand hand handshake hold ban tay huong sang ben phai"),
    em!("🫸", "rightwards_pushing_hand", 7, "bàn tay đẩy sang phải, chặn, chờ, đập tay, dừng lại, thôi, từ chối", "rightwards pushing hand", "rightwards_pushing_hand block five halt ban tay day sang phai chan cho dap dung lai thoi tu choi"),
    em!("🫺", "rightwards_thumb_sign", 7, "cầm, chỉ, đó, này, phải, trung lập", "rightwards thumb sign", "rightwards_thumb_sign grip neutral point cam chi do nay phai trung lap"),
    em!("↠", "rightwards_two_headed_arrow", 3, "mũi tên phải hai đầu", "rightwards two headed arrow", "rightwards_two_headed_arrow arrow headed rightwards mui ten phai hai dau"),
    em!("↝", "rightwards_wave_arrow", 3, "mũi tên sóng phải", "rightwards wave arrow", "rightwards_wave_arrow arrow rightwards wave mui ten song phai"),
    em!("🍠", "roasted_sweet_potato", 5, "đồ ăn, khoai lang nướng, ngọt", "roasted sweet potato", "roasted_sweet_potato food potato roasted do an khoai lang nuong ngot"),
    em!("🤖", "robot", 6, "mặt, quỷ, rô-bốt", "robot", "robot face monster mat quy ro-bot"),
    em!("🚀", "rocket", 7, "di chuyển, không gian, phóng, tên lửa", "rocket", "rocket launch rockets di chuyen khong gian phong ten lua"),
    em!("🤣", "rolling_on_the_floor_laughing", 6, "cười chảy nước mắt, cười sung sướng, mặt cười lăn cười bò, sàn", "rolling on the floor laughing", "rolling_on_the_floor_laughing crying face floor cuoi chay nuoc mat sung suong lan bo san"),
    em!("🐓", "rooster", 7, "chim, động vật, gà trống", "rooster", "rooster animal bird ornithology chim dong vat ga trong"),
    em!("🌹", "rose", 4, "cây, hoa hồng, màu đỏ, sang trọng, tình yêu, valentine, vẻ đẹp", "rose", "rose beauty elegant flower cay hoa hong mau do sang trong tinh yeu valentine ve dep"),
    em!("🏉", "rugby_football", 5, "bóng bầu dục, bóng đá, quả bóng, thể thao", "rugby football", "rugby_football ball football rugby bong bau duc da qua the thao"),
    em!("🎽", "running_shirt", 5, "áo chạy bộ, áo sơ mi, khăn quàng vai, vận động viên", "running shirt", "running_shirt athletics running sash ao chay bo so mi khan quang vai van dong vien"),
    em!("👟", "running_shoe", 2, "giày chạy bộ, giày đế mềm, quần áo, thể thao", "running shoe", "running_shoe athletic clothes clothing giay chay bo de mem quan ao the thao"),
    em!("😥", "sad_but_relieved_face", 1, "mặt thất vọng nhưng nhẹ nhõm, ngạc nhiên", "sad but relieved face", "sad_but_relieved_face anxious call close mat that vong nhung nhe nhom ngac nhien"),
    em!("♐", "sagittarius", 1, "cung hoàng đạo, lá số tử vi, người bắn cung, nhân mã", "sagittarius", "sagittarius archer horoscope cung hoang dao la so tu vi nguoi ban nhan ma"),
    em!("⛵", "sailboat", 1, "biển, du thuyền, khu nghỉ dưỡng, thuyền buồm", "sailboat", "sailboat boat resort bien du thuyen khu nghi duong buom"),
    em!("🍶", "sake", 5, "chai, cốc, đồ uống, quán ba, rượu sake", "sake", "sake bar beverage bottle chai coc do uong quan ba ruou"),
    em!("🧂", "salt", 6, "bình lắc, gia vị, muối", "salt", "salt condiment flavor mad binh lac gia vi muoi"),
    em!("🫡", "saluting_face", 7, "mặt chào, nắng, nhà binh, ok, quân đội, vâng", "saluting face", "saluting_face face good luck chao mat nang nha binh ok quan doi vang"),
    em!("🥪", "sandwich", 6, "bánh mỳ kẹp", "sandwich", "sandwich bread banh my kep"),
    em!("🥻", "sari", 6, "đầm, quần áo, sari, trang phục, váy, xari", "sari", "sari clothing dress dam quan ao trang phuc vay xari"),
    em!("🛰", "satellite", 7, "vệ tinh, vũ trụ", "satellite", "satellite space ve tinh vu tru"),
    em!("🎷", "saxophone", 5, "kèn saxophone, nhạc cụ", "saxophone", "saxophone instrument music sax ken nhac cu"),
    em!("🏫", "school", 5, "tòa nhà, trường học", "school", "school building toa nha truong hoc"),
    em!("🦂", "scorpio", 6, "cung bọ cạp, cung hoàng đạo", "scorpion", "scorpio scorpion scorpius bo cap cung hoang dao"),
    em!("📜", "scroll", 2, "cuộn giấy, cuộn sách", "scroll", "scroll paper cuon giay sach"),
    em!("🦭", "seal", 6, "chó biển, đại dương, động vật, hải cẩu, sư tử biển", "seal", "seal animal lion ocean cho bien dai duong dong vat hai cau su tu"),
    em!("🌱", "seedling", 4, "cây giống, cây non, nảy mầm, thực vật", "seedling", "seedling plant sapling cay giong non nay mam thuc vat"),
    em!("🤳", "selfie", 6, "điện thoại, máy ảnh, tự sướng", "selfie", "selfie camera phone dien thoai may anh tu suong"),
    em!("🕖", "seven_o_clock", 3, "00, 7, 7:00, bảy, đồng hồ, giờ", "seven o’clock", "seven_o_clock 0 7 00 bay dong ho gio"),
    em!("🕢", "seven_thirty", 3, "7, 7:30, bảy giờ ba mươi phút, đồng hồ", "seven-thirty", "seven_thirty 30 7 ba muoi bay gio phut dong ho"),
    em!("🦈", "shark", 6, "cá mập, động vật", "shark", "shark animal fish ca map dong vat"),
    em!("🌾", "sheaf_of_rice", 4, "bó lúa, bông lúa, gạo, thực vật", "sheaf of rice", "sheaf_of_rice ear grain grains bo lua bong gao thuc vat"),
    em!("🛡", "shield", 7, "cái khiên, vũ khí", "shield", "shield weapon cai khien vu khi"),
    em!("🚢", "ship", 7, "di chuyển, hành khách, tàu thủy, thuyền", "ship", "ship boat passenger di chuyen hanh khach tau thuy thuyen"),
    em!("🌠", "shooting_star", 4, "ngôi sao, phóng, rơi, sao băng", "shooting star", "shooting_star falling night shooting ngoi sao phong roi bang"),
    em!("🩳", "shorts", 7, "bộ đồ tắm, quần bơi, quần dài, quần lót, quần soóc", "shorts", "shorts bathing pants bo do tam quan boi dai lot sooc"),
    em!("🚿", "shower", 7, "nước, vòi hoa sen", "shower", "shower water nuoc voi hoa sen"),
    em!("🦐", "shrimp", 6, "nhỏ, thức ăn, tôm cua", "shrimp", "shrimp food shellfish nho thuc an tom cua"),
    em!("🔀", "shuffle_tracks_button", 3, "bắt chéo, mũi tên, nút xáo trộn bài", "shuffle tracks button", "shuffle_tracks_button arrow button crossed bat cheo mui ten nut xao tron bai"),
    em!("🤫", "shushing_face", 6, "im lặng, mặt ra dấu suỵt", "shushing face", "shushing_face face quiet shh im lang mat ra dau suyt"),
    em!("🤘", "sign_of_the_horns", 6, "ký hiệu cặp sừng, ngón tay, tuyệt vời", "sign of the horns", "sign_of_the_horns finger hand horns ky hieu cap sung ngon tay tuyet voi"),
    em!("🕕", "six_o_clock", 3, "00, 6, 6:00, đồng hồ, giờ, sáu", "six o’clock", "six_o_clock 6 00 clock dong ho gio sau"),
    em!("🕡", "six_thirty", 3, "6, 6:30, đồng hồ, sáu giờ ba mươi phút", "six-thirty", "six_thirty 30 6 ba muoi dong ho sau gio phut"),
    em!("⛷", "ski", 1, "người trượt tuyết", "skier", "ski skier snow nguoi truot tuyet"),
    em!("🎿", "skis", 5, "thể thao, ván trượt tuyết", "skis", "skis ski snow the thao truot tuyet van"),
    em!("💀", "skull", 2, "cái chết, đầu lâu, mặt, quái vật, truyện cổ tích", "skull", "skull body dead death cai chet dau lau mat quai vat truyen co tich"),
    em!("☠", "skull_and_crossbones", 1, "cái chết, đầu lâu xương chéo, mặt, quái vật, sọ", "skull and crossbones", "skull_and_crossbones bone crossbones dead cai chet dau lau xuong cheo mat quai vat so"),
    em!("🦨", "skunk", 6, "chồn hôi mỹ, động vật, mùi hôi", "skunk", "skunk animal stink chon hoi my dong vat mui"),
    em!("😪", "sleepy_face", 1, "khóc, mặt buồn ngủ", "sleepy face", "sleepy_face crying face good buon ngu khoc mat"),
    em!("🙁", "slightly_frowning_face", 1, "mặt hơi cau mày", "slightly frowning face", "slightly_frowning_face face frown frowning cau may mat hoi"),
    em!("🙂", "slightly_smiling_face", 1, "mặt cười mỉm", "slightly smiling face", "slightly_smiling_face face happy slightly cuoi mat mim"),
    em!("🛩", "small_airplane", 7, "máy bay, nhỏ, tàu bay", "small airplane", "small_airplane aeroplane airplane plane may bay nho tau"),
    em!("🔹", "small_blue_diamond", 3, "hình học, hình thoi nhỏ màu lam", "small blue diamond", "small_blue_diamond blue diamond geometric hinh hoc thoi nho mau lam"),
    em!("🔸", "small_orange_diamond", 3, "hình học, hình thoi nhỏ màu cam", "small orange diamond", "small_orange_diamond diamond geometric orange hinh hoc thoi nho mau cam"),
    em!("😄", "smile", 1, "mặt cười miệng há mắt cười, mở", "grinning face with smiling eyes", "smile eye eyes face cuoi mat mieng ha mo"),
    em!("😻", "smiling_cat_with_heart_eyes", 1, "con mèo, khuôn mặt, mặt mèo cười mắt hình trái tim, nụ cười, thân ái", "smiling cat with heart-eyes", "smiling_cat_with_heart_eyes animal cat eye con meo hinh trai tim khuon mat cuoi nu than ai"),
    em!("☺", "smiling_face", 1, "cười, mặt, thoải mái, thư giãn", "smiling face", "smiling_face face happy outlined cuoi mat thoai mai thu gian"),
    em!("🤗", "smiling_face_with_open_hands", 6, "mặt, ôm", "smiling face with open hands", "smiling_face_with_open_hands face hands hug mat om"),
    em!("🥲", "smiling_face_with_tear", 6, "biết ơn, mặt cười với nước mắt, mỉm cười, nhẹ nhõm, tự hào, xúc động", "smiling face with tear", "smiling_face_with_tear face glad grateful biet on mat cuoi voi nuoc mim nhe nhom tu hao xuc dong"),
    em!("🐌", "snail", 7, "động vật, ốc sên, thiên nhiên, vườn", "snail", "snail animal escargot garden dong vat oc sen thien nhien vuon"),
    em!("🐍", "snake", 7, "chòm sao xà phu, cung hoàng đạo, động vật, rắn, vật mang", "snake", "snake animal bearer ophiuchus chom sao xa phu cung hoang dao dong vat ran mang"),
    em!("🏔", "snow_capped_mountain", 5, "đỉnh núi phủ tuyết, lạnh", "snow-capped mountain", "snow_capped_mountain cold mountain snow dinh nui phu tuyet lanh"),
    em!("🏂", "snowboarder", 5, "người trượt ván tuyết, ván trượt tuyết", "snowboarder", "snowboarder ski snow snowboard nguoi truot van tuyet"),
    em!("❄", "snowflake", 7, "bông tuyết, lạnh, thời tiết", "snowflake", "snowflake cold snow bong tuyet lanh thoi tiet"),
    em!("☃", "snowman", 1, "lạnh, người tuyết", "snowman", "snowman cold man snow lanh nguoi tuyet"),
    em!("⛄", "snowman_without_snow", 1, "lạnh, người tuyết không có tuyết", "snowman without snow", "snowman_without_snow cold man snow lanh nguoi tuyet khong co"),
    em!("⚽", "soccer_ball", 1, "bóng đá, quả bóng, thể thao vua, túc cầu", "soccer ball", "soccer_ball ball football futbol bong da qua the thao vua tuc cau"),
    em!("🧦", "socks", 6, "bít tất, vớ", "socks", "socks stocking bit tat vo"),
    em!("🥎", "softball", 6, "bao tay, bóng mềm, ném bóng dưới vai, thể thao", "softball", "softball ball glove bao tay bong mem nem duoi vai the thao"),
    em!("🔜", "soon_arrow", 3, "mũi tên soon", "soon arrow", "soon_arrow arrow brb omw mui ten soon"),
    em!("🆘", "sos_button", 7, "nút sos, trợ giúp", "sos button", "sos_button button help sos nut tro giup"),
    em!("♠", "spade_suit", 1, "bộ bài bích, bộ bích, trò chơi", "spade suit", "spade_suit card game spade bai bo bich tro choi"),
    em!("🍝", "spaghetti", 5, "nhà hàng, pasta, spaghetti, thịt viên, thức ăn", "spaghetti", "spaghetti food meatballs pasta nha hang thit vien thuc an"),
    em!("❇", "sparkle", 7, "lấp lánh", "sparkle", "sparkle lap lanh"),
    em!("🎇", "sparkler", 5, "chói sáng, lễ kỷ niệm, pháo bông, pháo hoa", "sparkler", "sparkler boom celebration fireworks choi sang le ky niem phao bong hoa"),
    em!("🙊", "speak_no_evil_monkey", 1, "cấm, khỉ không nói điều xấu, mặt", "speak-no-evil monkey", "speak_no_evil_monkey animal evil face cam dieu xau khi khong noi mat"),
    em!("🔉", "speaker_medium_volume", 3, "âm lượng loa trung bình, âm thanh", "speaker medium volume", "speaker_medium_volume medium sound speaker am luong loa trung binh thanh"),
    em!("🗣", "speaking_head", 3, "cái đầu, đầu người đang nói, hình bóng, khuôn mặt", "speaking head", "speaking_head face head silhouette cai dau dang noi nguoi hinh bong khuon mat"),
    em!("💬", "speech_balloon", 2, "bài diễn văn, bong bóng lời nói, hài hước, thoại", "speech balloon", "speech_balloon balloon bubble comic bai dien van bong loi noi hai huoc thoai"),
    em!("🕷", "spider", 3, "côn trùng, nhện", "spider", "spider animal insect con trung nhen"),
    em!("🕸", "spider_web", 3, "mạng nhện", "spider web", "spider_web spider web mang nhen"),
    em!("🗓", "spiral_calendar", 3, "lịch gáy xoắn", "spiral calendar", "spiral_calendar calendar pad spiral gay xoan lich"),
    em!("🐚", "spiral_shell", 7, "bãi biển, động vật, vỏ xoắn ốc", "spiral shell", "spiral_shell animal beach conch bai bien dong vat vo xoan oc"),
    em!("🚙", "sport_utility_vehicle", 7, "giải trí, ô tô, tiện ích thể thao, xe cộ, xe thể thao đa dụng", "sport utility vehicle", "sport_utility_vehicle car drive recreational giai tri o to tien ich the thao xe co da dung"),
    em!("🏅", "sports_medal", 5, "chiến thắng, huy chương thể thao, huy chương vàng, vô địch", "sports medal", "sports_medal award gold medal chien thang huy chuong the thao vang vo dich"),
    em!("🐳", "spouting_whale", 7, "bãi biển, cá voi, đại dương, động vật, khuôn mặt, phun nước", "spouting whale", "spouting_whale animal beach face bai bien ca voi dai duong dong vat khuon mat phun nuoc"),
    em!("🦑", "squid", 6, "động vật, mực ống, thân mềm, thức ăn", "squid", "squid animal food mollusk dong vat muc ong than mem thuc an"),
    em!("😝", "squinting_face_with_tongue", 1, "hương vị, kinh khủng, mặt thè lưỡi mắt nhắm chặt", "squinting face with tongue", "squinting_face_with_tongue closed eye eyes huong vi kinh khung luoi mat the nham chat"),
    em!("🏟", "stadium", 5, "sân vận động", "stadium", "stadium san van dong"),
    em!("⭐", "star", 3, "ngôi sao, thiên văn", "star", "star astronomy medium ngoi sao thien van"),
    em!("☪", "star_and_crescent", 1, "hồi giáo, người theo đạo hồi, sao và trăng lưỡi liềm, tôn giáo", "star and crescent", "star_and_crescent crescent islam muslim hoi giao nguoi theo dao sao va trang luoi liem ton"),
    em!("🩺", "stethoscope", 7, "bác sĩ, ống nghe, tim, y tế", "stethoscope", "stethoscope doctor heart medicine bac si ong nghe tim y te"),
    em!("⏹", "stop_button", 7, "hình vuông, nút dừng", "stop button", "stop_button button square stop dung hinh vuong nut"),
    em!("⏱", "stopwatch", 7, "đồng hồ bấm giờ, thời gian", "stopwatch", "stopwatch clock time dong ho bam gio thoi gian"),
    em!("☀", "sun", 1, "mặt trời, nắng, nóng, sáng, thời tiết, tia", "sun", "sun bright rays space mat troi nang nong sang thoi tiet tia"),
    em!("🌥", "sun_behind_large_cloud", 4, "mặt trời sau đám mây lớn", "sun behind large cloud", "sun_behind_large_cloud behind cloud sun mat troi sau dam may lon"),
    em!("🌦", "sun_behind_rain_cloud", 4, "mặt trời sau đám mây mưa", "sun behind rain cloud", "sun_behind_rain_cloud behind cloud rain mat troi sau dam may mua"),
    em!("🌤", "sun_behind_small_cloud", 4, "mặt trời sau đám mây nhỏ", "sun behind small cloud", "sun_behind_small_cloud behind cloud sun mat troi sau dam may nho"),
    em!("🌻", "sunflower", 4, "hoa hướng dương, mặt trời, thực vật", "sunflower", "sunflower flower outdoors plant hoa huong duong mat troi thuc vat"),
    em!("😎", "sunglasses", 1, "mặt cười đeo kính, mặt trời, phong cách, sáng", "smiling face with sunglasses", "sunglasses awesome beach bright kinh mat cuoi deo troi phong cach sang ngau cool"),
    em!("🌅", "sunrise", 4, "bình minh, buổi sáng, mặt trời, thiên nhiên", "sunrise", "sunrise morning nature sun binh minh buoi sang mat troi thien nhien"),
    em!("🌇", "sunset", 4, "chạng vạng, hoàng hôn, mặt trời", "sunset", "sunset building dusk sun chang vang hoang hon mat troi"),
    em!("🍣", "sushi", 5, "sushi, thực phẩm", "sushi", "sushi food thuc pham"),
    em!("🚟", "suspension_railway", 7, "đường sắt trên cao, treo", "suspension railway", "suspension_railway railway suspension duong sat tren cao treo"),
    em!("🦢", "swan", 6, "chim, thiên nga non, vịt con xấu xí", "swan", "swan animal bird cygnet chim thien nga non vit con xau xi"),
    em!("💦", "sweat_droplets", 2, "bắn tung tóe, giọt mồ hôi, giọt nước, hài hước, tập thể dục", "sweat droplets", "sweat_droplets comic drip droplet ban tung toe giot mo hoi nuoc hai huoc tap the duc"),
    em!("⚧", "symbol", 1, "biểu tượng chuyển giới, người chuyển giới", "transgender symbol", "symbol transgender bieu tuong chuyen gioi nguoi"),
    em!("💉", "syringe", 2, "bệnh, kim, ống tiêm, thuốc, vắc-xin", "syringe", "syringe doctor flu medicine benh kim ong tiem thuoc vac-xin"),
    em!("👕", "t_shirt", 2, "áo phông, áo sơ mi, áo thun, quần áo", "t-shirt", "t_shirt blue casual clothes ao phong so mi thun quan"),
    em!("🥡", "takeout_box", 6, "cái xô, đũa, giao hàng, hàu, hộp, mang đi đồ ăn", "takeout box", "takeout_box box chopsticks delivery cai xo dua giao hang hau hop mang di do an"),
    em!("🫔", "tamale", 7, "bánh tamale, cuốn, mexico, pamonha, thực phẩm", "tamale", "tamale food mexican pamonha banh cuon mexico thuc pham"),
    em!("♉", "taurus", 1, "bò đực, chòm sao, cung hoàng đạo, kim ngưu, lá số tử vi", "taurus", "taurus bull horoscope ox bo duc chom sao cung hoang dao kim nguu la so tu vi"),
    em!("🍵", "teacup_without_handle", 5, "cốc, đồ uống, tách trà không có quai", "teacup without handle", "teacup_without_handle beverage cup drink coc do uong tach tra khong co quai"),
    em!("📆", "tear_off_calendar", 2, "quyển lịch bloc", "tear-off calendar", "tear_off_calendar calendar tear-off lich quyen bloc"),
    em!("🧸", "teddy_bear", 6, "đồ chơi, gấu bông, nhồi bông, vải lông", "teddy bear", "teddy_bear bear plaything plush do choi gau bong nhoi vai long"),
    em!("📞", "telephone_receiver", 2, "ống nghe điện thoại bàn", "telephone receiver", "telephone_receiver communication phone receiver dien thoai ong nghe ban"),
    em!("📺", "television", 2, "tivi, tv, video", "television", "television tv video tivi"),
    em!("🕥", "ten_thirty", 3, "10, 10:30, đồng hồ, mười giờ ba mươi phút", "ten-thirty", "ten_thirty 10 30 ba muoi dong ho gio phut"),
    em!("🎾", "tennis", 5, "cái vợt, quả bóng, quần vợt", "tennis", "tennis ball racquet sport cai vot qua bong quan"),
    em!("⛺", "tent", 1, "cắm trại, lều", "tent", "tent camping cam trai leu"),
    em!("🌡", "thermometer", 4, "nhiệt kế, thời tiết", "thermometer", "thermometer weather nhiet ke thoi tiet"),
    em!("🤔", "thinking", 6, "đang suy nghĩ, mặt suy nghĩ", "thinking face", "thinking chin consider face dang suy nghi mat think"),
    em!("🩴", "thong_sandal", 7, "dép đi biển, dép lê, dép xỏ ngón, zōri", "thong sandal", "thong_sandal beach flip flop dep di bien le xo ngon zōri"),
    em!("💭", "thought_balloon", 2, "bong bóng suy nghĩ, hài hước, khí cầu", "thought balloon", "thought_balloon balloon bubble cartoon bong suy nghi hai huoc khi cau"),
    em!("🕒", "three_o_clock", 3, "00, 3, 3:00, ba, đồng hồ, giờ", "three o’clock", "three_o_clock 3 00 clock ba dong ho gio"),
    em!("🕞", "three_thirty", 3, "3, 3:30, ba giờ ba mươi phút, đồng hồ", "three-thirty", "three_thirty 3 30 ba gio muoi phut dong ho"),
    em!("👎", "thumbsdown", 2, "-1, dấu ra hiệu từ chối, không thích, ngón tay cái, xuống", "thumbs down", "thumbsdown -1 bad dislike dau ra hieu tu choi khong thich ngon tay cai xuong"),
    em!("👍", "thumbsup", 2, "+1, dấu ra hiệu đồng ý, lên, ngón tay cái", "thumbs up", "thumbsup +1 good hand dau ra hieu dong y len ngon tay cai like"),
    em!("🐅", "tiger", 7, "dã thú, động vật, hổ, sở thú", "tiger", "tiger animal big cat da thu dong vat ho so"),
    em!("🐯", "tiger_face", 7, "dã thú, động vật, hổ, mặt", "tiger face", "tiger_face animal big cat da thu dong vat ho mat"),
    em!("⏲", "timer_clock", 7, "đồng hồ hẹn giờ", "timer clock", "timer_clock clock timer dong ho hen gio"),
    em!("🚽", "toilet", 7, "bệ xí, bồn cầu", "toilet", "toilet bathroom be xi bon cau"),
    em!("🗼", "tokyo", 3, "tháp, tokyo", "tokyo tower", "tokyo tower thap"),
    em!("🍅", "tomato", 5, "cà chua, rau, thực vật", "tomato", "tomato food fruit ca chua rau thuc vat"),
    em!("👅", "tongue", 7, "cơ thể, lưỡi", "tongue", "tongue body lick slurp co the luoi"),
    em!("🧰", "toolbox", 6, "cơ khí, hòm, hộp dụng cụ, thợ máy", "toolbox", "toolbox box chest mechanic co khi dung cu hom hop tho may"),
    em!("🔝", "top_arrow", 3, "lên, mũi tên top", "top arrow", "top_arrow arrow homie top len mui ten"),
    em!("🎩", "top_hat", 5, "cái mũ, đầu, mũ chóp cao, quần áo", "top hat", "top_hat clothes clothing fancy cai mu dau chop cao quan ao"),
    em!("🌪", "tornado", 4, "cơn lốc, lốc xoáy, mây, thời tiết", "tornado", "tornado cloud weather con loc xoay may thoi tiet"),
    em!("🖲", "trackball", 3, "bi xoay, máy tính", "trackball", "trackball computer bi xoay may tinh"),
    em!("🚜", "tractor", 7, "máy kéo, xe cộ", "tractor", "tractor vehicle may keo xe co"),
    em!("™", "trade_mark", 7, "dấu, nhãn hiệu, tm", "trade mark", "trade_mark mark tm trade dau nhan hieu"),
    em!("🚆", "train", 7, "đường sắt, tàu hỏa", "train", "train arrived choo railway duong sat tau hoa"),
    em!("🚊", "tram", 7, "ô tô điện, xe điện", "tram", "tram trolleybus o to dien xe"),
    em!("🚋", "tram_car", 7, "ô tô điện, tàu điện, toa xe, xe điện", "tram car", "tram_car bus car tram o to dien tau toa xe"),
    em!("📐", "triangular_ruler", 2, "bộ, thước kẻ, thước tam giác", "triangular ruler", "triangular_ruler angle math rule bo tam giac thuoc ke"),
    em!("🧌", "troll", 6, "giả tưởng, người khổng lồ độc ác, quái vật, truyện cổ tích", "troll", "troll fairy fantasy monster gia tuong nguoi khong lo doc ac quai vat truyen co tich"),
    em!("🚎", "trolleybus", 7, "ô tô điện, xe buýt, xe điện, xe goòng", "trolleybus", "trolleybus bus tram trolley o to dien xe buyt goong"),
    em!("🍹", "tropical_drink", 5, "đồ uống nhiệt đới, quán bar", "tropical drink", "tropical_drink alcohol bar booze do uong nhiet doi quan"),
    em!("🐠", "tropical_fish", 7, "cá nhiệt đới, động vật", "tropical fish", "tropical_fish animal fish fishes ca nhiet doi dong vat"),
    em!("🎺", "trumpet", 5, "kèn trumpet, nhạc cụ", "trumpet", "trumpet instrument music ken nhac cu"),
    em!("🌷", "tulip", 4, "hoa tulip, thực vật", "tulip", "tulip blossom flower growth hoa thuc vat"),
    em!("🥃", "tumbler_glass", 6, "cốc vại, ly đáy phẳng, ngụm, rượu whisky", "tumbler glass", "tumbler_glass glass liquor scotch coc vai ly day phang ngum ruou whisky"),
    em!("🦃", "turkey", 6, "chim, gà tây, tạ ơn", "turkey", "turkey bird gobble thanksgiving chim ga tay ta on"),
    em!("🐢", "turtle", 7, "con rùa, động vật, rùa nước ngọt", "turtle", "turtle animal terrapin tortoise con rua dong vat nuoc ngot"),
    em!("🕛", "twelve_o_clock", 3, "00, 12, 12:00, đồng hồ, mười hai giờ", "twelve o’clock", "twelve_o_clock 12 00 clock dong ho gio muoi hai"),
    em!("🕧", "twelve_thirty", 3, "12, 12:30, đồng hồ, mười hai giờ ba mươi phút", "twelve-thirty", "twelve_thirty 12 30 ba muoi dong ho hai gio phut"),
    em!("🐫", "two_hump_camel", 7, "cái bướu, con lạc đà, động vật, lạc đà bactrian, lạc đà hai bướu, sa mạc", "two-hump camel", "two_hump_camel animal bactrian camel cai buou con lac da dong vat hai sa mac"),
    em!("🕑", "two_o_clock", 3, "00, 2, 2:00, đồng hồ, hai giờ", "two o’clock", "two_o_clock 2 00 clock dong ho gio hai"),
    em!("🕝", "two_thirty", 3, "2, 2:30, đồng hồ, hai giờ ba mươi phút", "two-thirty", "two_thirty 2 30 ba muoi dong ho hai gio phut"),
    em!("☂", "umbrella", 1, "cái ô, che mưa, quần áo", "umbrella", "umbrella clothing rain cai o che mua quan ao"),
    em!("☔", "umbrella_with_rain_drops", 1, "cái ô với những giọt nước mưa, chiếc ô, ô che mưa, quần áo, rơi", "umbrella with rain drops", "umbrella_with_rain_drops clothing drop drops cai o voi nhung giot nuoc mua chiec che quan ao roi"),
    em!("🦄", "unicorn", 6, "mặt kỳ lân", "unicorn", "unicorn face ky lan mat"),
    em!("⬆", "up_arrow", 3, "bắc, chính, hướng, mũi tên lên", "up arrow", "up_arrow arrow cardinal direction bac chinh huong mui ten len"),
    em!("🆙", "up_button", 7, "dấu, nút up!, up", "up! button", "up_button button mark up dau nut"),
    em!("↕", "up_down_arrow", 3, "mũi tên hai chiều, mũi tên hai hướng, mũi tên lên xuống", "up-down arrow", "up_down_arrow arrow up-down mui ten hai chieu huong len xuong"),
    em!("↨", "up_down_arrow_with_base", 3, "mũi tên lên xuống có nét ngang", "up down arrow with base", "up_down_arrow_with_base arrow base down mui ten len xuong co net ngang"),
    em!("↖", "up_left_arrow", 3, "mũi tên lên bên trái, nhiều hướng, tây bắc", "up-left arrow", "up_left_arrow arrow direction intercardinal huong mui ten len ben trai nhieu tay bac"),
    em!("↗", "up_right_arrow", 3, "đông bắc, mũi tên lên bên phải, nhiều hướng", "up-right arrow", "up_right_arrow arrow direction intercardinal dong bac huong mui ten len ben phai nhieu"),
    em!("◠", "upper_half_circle", 7, "nửa hình tròn trên", "upper half circle", "upper_half_circle circle half upper nua hinh tron tren"),
    em!("◜", "upper_left_quadrant_circular", 7, "cung tròn góc phần tư phía trên bên trái", "upper left quadrant circular arc", "upper_left_quadrant_circular arc circular left cung tron goc phan tu phia tren ben trai"),
    em!("◝", "upper_right_quadrant_circular", 7, "cung tròn góc phần tư phía trên bên phải", "upper right quadrant circular arc", "upper_right_quadrant_circular arc circular quadrant cung tron goc phan tu phia tren ben phai"),
    em!("🙃", "upside_down_face", 1, "mặt lộn ngược", "upside-down face", "upside_down_face face hehe smile lon nguoc mat"),
    em!("↥", "upwards_arrow_from_bar", 3, "mũi tên hướng lên từ thanh", "upwards arrow from bar", "upwards_arrow_from_bar arrow bar from mui ten huong len tu thanh"),
    em!("🔼", "upwards_button", 3, "đỏ, mũi tên, nút đi lên", "upwards button", "upwards_button arrow button red do mui ten nut di len"),
    em!("↟", "upwards_two_headed_arrow", 3, "mũi tên hướng lên hai đầu", "upwards two headed arrow", "upwards_two_headed_arrow arrow headed two mui ten huong len hai dau"),
    em!("✌", "victory_hand", 7, "chữ v, tay chiến thắng", "victory hand", "victory_hand hand peace v chien thang chu tay"),
    em!("🎻", "violin", 5, "đàn violin, nhạc cụ", "violin", "violin instrument music dan nhac cu"),
    em!("♍", "virgo", 1, "cung hoàng đạo, lá số tử vi, xử nữ", "virgo", "virgo horoscope zodiac cung hoang dao la so tu vi xu nu"),
    em!("🇻🇳", "vn", 7, "vietnam co vn quoc ky", "vietnam flag vn", "vn vietnam flag co quoc ky"),
    em!("🏐", "volleyball", 5, "bóng chuyền, quả bóng, trò chơi", "volleyball", "volleyball ball game bong chuyen qua tro choi"),
    em!("🆚", "vs_button", 7, "đấu với, nút vs", "vs button", "vs_button button versus vs dau voi nut"),
    em!("🖖", "vulcan_salute", 3, "ngón tay, spock, tay thần lửa", "vulcan salute", "vulcan_salute finger hand hands ngon tay spock than lua"),
    em!("🧇", "waffle", 6, "bánh quế, bữa sáng, cứng cỏi, thiếu quyết đoán", "waffle", "waffle breakfast indecisive iron banh que bua sang cung coi thieu quyet doan"),
    em!("🌘", "waning_crescent_moon", 4, "không gian, mặt trăng, trăng lưỡi liềm cuối tháng", "waning crescent moon", "waning_crescent_moon crescent moon space cuoi thang khong gian luoi liem mat trang"),
    em!("⚠️", "warning", 1, "cảnh báo, thận trọng", "warning", "warning caution canh bao than trong warn"),
    em!("🗑", "wastebasket", 3, "sọt rác", "wastebasket", "wastebasket can garbage trash sot rac"),
    em!("⌚", "watch", 7, "đồng hồ đeo tay, thời gian", "watch", "watch clock time dong ho deo tay thoi gian"),
    em!("🐃", "water_buffalo", 7, "động vật, trâu nước, vườn thú", "water buffalo", "water_buffalo animal buffalo water dong vat nuoc trau vuon thu"),
    em!("🚾", "water_closet", 7, "nhà vệ sinh, nước, phòng vệ sinh, wc", "water closet", "water_closet bathroom closet lavatory nha ve sinh nuoc phong wc"),
    em!("🍉", "watermelon", 5, "dưa hấu, hoa quả", "watermelon", "watermelon fruit dua hau hoa qua"),
    em!("👋", "wave", 7, "chào nhé, có ai ở đó không?, đang vẫy, vẫy tay nè, xin chào", "waving hand", "wave bye cya g2g chao nhe co ai o do khong dang vay tay ne xin"),
    em!("🌔", "waxing_gibbous_moon", 4, "mặt trăng, trăng khuyết, tròn dần", "waxing gibbous moon", "waxing_gibbous_moon gibbous moon space mat trang khuyet tron dan"),
    em!("🙀", "weary_cat", 1, "mặt mèo mệt lử, mệt mỏi, ngạc nhiên, ôi", "weary cat", "weary_cat animal cat face mat meo met lu moi ngac nhien oi"),
    em!("🐋", "whale", 7, "bờ biển, cá voi, đại dương, động vật", "whale", "whale animal beach ocean bo bien ca voi dai duong dong vat"),
    em!("🛞", "wheel", 7, "bánh xe, hình tròn, lốp xe, xoay", "wheel", "wheel car circle tire banh xe hinh tron lop xoay"),
    em!("🦯", "white_cane", 6, "gậy dò đường, hỗ trợ tiếp cận, khiếm thị, mù", "white cane", "white_cane accessibility blind cane gay do duong ho tro tiep can khiem thi mu"),
    em!("⚪", "white_circle", 1, "hình học, hình tròn màu trắng", "white circle", "white_circle circle geometric white hinh hoc tron mau trang"),
    em!("🏳", "white_flag", 5, "cờ trắng, vẫy", "white flag", "white_flag flag waving white co trang vay"),
    em!("💮", "white_flower", 2, "hoa trắng", "white flower", "white_flower flower white hoa trang"),
    em!("🤍", "white_heart", 6, "trái tim màu trắng", "white heart", "white_heart 143 heart white mau trang trai tim"),
    em!("◽", "white_medium_small_square", 7, "hình học, hình vuông nhỏ vừa màu trắng", "white medium-small square", "white_medium_small_square geometric medium-small square hinh hoc vuong nho vua mau trang"),
    em!("◻", "white_medium_square", 7, "hình học, hình vuông trung bình màu trắng", "white medium square", "white_medium_square geometric medium square hinh hoc vuong trung binh mau trang"),
    em!("▫", "white_small_square", 7, "hình học, hình màu trắng, hình vuông màu trắng, hình vuông nhỏ màu trắng", "white small square", "white_small_square geometric small square hinh hoc mau trang vuong nho"),
    em!("🔳", "white_square_button", 3, "hình học, mờ, nút hình vuông màu trắng", "white square button", "white_square_button button geometric outlined hinh hoc vuong mo nut mau trang"),
    em!("🥀", "wilted_flower", 6, "héo, hoa", "wilted flower", "wilted_flower dying flower wilted heo hoa"),
    em!("🎐", "wind_chime", 5, "chuông, gió, kêu vang, lễ kỷ niệm", "wind chime", "wind_chime bell celebration chime chuong gio keu vang le ky niem"),
    em!("🍷", "wine_glass", 5, "đồ uống, ly rượu vang, quán ba", "wine glass", "wine_glass alcohol bar beverage do uong ly ruou vang quan ba"),
    em!("😉", "winking_face", 1, "mặt nháy mắt", "winking face", "winking_face face flirt heartbreaker mat nhay"),
    em!("😜", "winking_face_with_tongue", 1, "mặt lè lưỡi nháy mắt, nói đùa", "winking face with tongue", "winking_face_with_tongue crazy epic eye luoi mat le nhay noi dua"),
    em!("🐺", "wolf", 7, "mặt chó sói", "wolf", "wolf animal face cho soi mat"),
    em!("👩", "woman", 2, "người lớn, phụ nữ", "woman", "woman adult lady nguoi lon phu nu"),
    em!("👫", "woman_and_man_holding_hands", 2, "cầm, cặp đôi, người đàn ông và phụ nữ nắm tay", "woman and man holding hands", "woman_and_man_holding_hands bae bestie bff cam cap doi dan ong nam tay nguoi va phu nu"),
    em!("💃", "woman_dancing", 2, "người phụ nữ đang khiêu vũ, nhảy", "woman dancing", "woman_dancing dance dancer dancing khieu vu nguoi phu nu dang nhay"),
    em!("👒", "woman_s_hat", 2, "cái mũ, mũ phụ nữ, quần áo", "woman’s hat", "woman_s_hat clothes clothing garden cai mu phu nu quan ao"),
    em!("👡", "woman_s_sandal", 2, "giày, phụ nữ, quần áo, xăng đan nữ", "woman’s sandal", "woman_s_sandal clothing sandal shoe giay phu nu quan ao xang dan"),
    em!("👭", "women_holding_hands", 2, "bạn tốt nhất, cặp đôi đồng tính nữ, hai người phụ nữ nắm tay", "women holding hands", "women_holding_hands bae bestie bff ban tot nhat cap doi dong tinh nu hai nguoi phu nam tay"),
    em!("🚺", "women_s_room", 7, "nhà vệ sinh nữ, phòng vệ sinh, wc", "women’s room", "women_s_room bathroom lavatory restroom nha ve sinh nu phong wc"),
    em!("🥴", "woozy_face", 6, "chếnh choáng, chóng mặt, mặt choáng váng, mắt đảo điên, miệng uốn lượn, say xỉn", "woozy face", "woozy_face dizzy drunk eyes chenh choang chong mat vang dao dien mieng uon luon say xin"),
    em!("🪱", "worm", 7, "động vật, giun đất, giun đốt, ký sinh trùng, sâu", "worm", "worm animal annelid earthworm dong vat giun dat dot ky sinh trung sau"),
    em!("😟", "worried_face", 1, "mặt lo lắng", "worried face", "worried_face anxious butterflies face lo lang mat"),
    em!("🔧", "wrench", 3, "chìa vặn, cờ lê, dụng cụ", "wrench", "wrench home improvement spanner chia van co le dung cu"),
    em!("✍", "writing_hand", 7, "bàn tay đang viết", "writing hand", "writing_hand hand write writing ban tay dang viet"),
    em!("❌", "x", 7, "dấu gạch chéo, hủy, nhân, x", "cross mark", "x cancel cross dau gach cheo huy nhan no"),
    em!("🧶", "yarn", 6, "cuộn len, đan bằng kim móc, sợi", "yarn", "yarn ball crochet knit cuon len dan bang kim moc soi"),
    em!("🟡", "yellow_circle", 7, "hình tròn màu vàng, vòng tròn", "yellow circle", "yellow_circle circle yellow hinh tron mau vang vong"),
    em!("🟨", "yellow_square", 7, "hình vuông màu vàng, ô vuông", "yellow square", "yellow_square card penalty square hinh vuong mau vang o"),
    em!("💴", "yen_banknote", 2, "hoá đơn, tiền giấy yên, tiền tệ", "yen banknote", "yen_banknote bank banknote bill hoa don tien giay yen te"),
    em!("🤪", "zany_face", 6, "lớn, mắt, mặt làm trò hề, ngốc, nhỏ", "zany face", "zany_face crazy eye eyes lon mat lam tro he ngoc nho"),
    em!("🦓", "zebra", 6, "ngựa vằn, sọc", "zebra", "zebra animal stripe ngua van soc"),
    em!("🤐", "zipper_mouth_face", 6, "khóa kéo, mặt có miệng bị kéo khóa", "zipper-mouth face", "zipper_mouth_face face keep mouth khoa keo mat co mieng bi"),
    em!("💤", "zzz", 2, "buồn ngủ, đang ngủ, hài hước, mệt, ngất rồi", "zzz", "zzz comic good goodnight buon ngu dang hai huoc met ngat roi"),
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
    ("-_-", &["😑", "😶"],),
    (":'(", &["😢", "😭"],),
    (":-(", &["🙁", "😢"],),
    (":-)", &["😄", "😁"],),
    (":-*", &["😘"],),
    (":-D", &["😁", "😄"],),
    (":-P", &["😜"],),
    (":o)", &["🙂", "🤡"],),
    (";-)", &["😉"],),
    (";o)", &["😄", "😇"],),
    ("</3", &["💔"],),
    (">:(", &["😡", "😠"],),
    (":(", &["🙁", "☹", "😢"],),
    (":)", &["😄", "😁", "😂"],),
    (":*", &["😘"],),
    (":D", &["😁", "😄", "😂"],),
    (":O", &["😲"],),
    (":P", &["😜", "🤪"],),
    (":o", &["😮", "😲"],),
    (":p", &["😜"],),
    (";)", &["😉"],),
    ("<3", &["❤️", "😍"],),
    ("B)", &["😎", "🤓"],),
    ("XD", &["😁", "😂"],),
    ("^^", &["😄", "😁"],),
    ("xD", &["😁", "😂"],),
];
/// EMOJI-2: cac ky tu co the la ky tu CUOI cua mot emoticon (perf gate cho hot path).
pub static EMOTICON_END_CHARS: &[char] = &['(', ')', '*', '-', '3', 'D', 'O', 'P', '^', 'o', 'p'];
/// EMOJI-2: gate O(1) cho hot path — `matches!` biên dịch thành jump-table.
pub const fn is_emoticon_end_char(c: char) -> bool {
    matches!(c, '(' | ')' | '*' | '-' | '3' | 'D' | 'O' | 'P' | '^' | 'o' | 'p')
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
            // E156: mọi từ của `hay` (trước `take(16)` bỏ sót từ khoá VI đứng sau).
            for w in e.hay.split_whitespace() {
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
