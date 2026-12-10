import type { Localized } from '../config/site'

export const pages = {
  home: {
    en: [
      'Live wallpapers for Windows',
      'Make your Windows desktop your own with local images, live video wallpapers and playback controls designed around your day.',
    ],
    vi: [
      'Hình nền động cho Windows',
      'Cá nhân hóa desktop Windows bằng ảnh, video cục bộ và các tùy chọn phát phù hợp với cách bạn sử dụng máy.',
    ],
  },
  features: {
    en: [
      'Features',
      'Explore the AuraWallpaper library, native wallpaper playback, playlists and resource controls for Windows.',
    ],
    vi: [
      'Tính năng',
      'Khám phá thư viện, trình phát hình nền native, danh sách phát và các chế độ quản lý tài nguyên của AuraWallpaper.',
    ],
  },
  'whats-new': {
    en: [
      'What’s new',
      'Explore local music, the mini player and YouTube video and playlist support in AuraWallpaper 1.0.3.',
    ],
    vi: [
      'Có gì mới',
      'Khám phá nhạc local, trình phát thu nhỏ, video và playlist YouTube trong AuraWallpaper 1.0.3.',
    ],
  },
  showcase: {
    en: [
      'Showcase',
      'See AuraWallpaper on Windows and explore the original wallpaper samples included with the desktop app.',
    ],
    vi: [
      'Trình diễn',
      'Xem giao diện AuraWallpaper trên Windows và các hình nền mẫu được tạo riêng cho ứng dụng.',
    ],
  },
  performance: {
    en: [
      'Performance',
      'See how AuraWallpaper uses Rust, MPV and playback profiles to manage live wallpaper resources on Windows.',
    ],
    vi: [
      'Hiệu năng',
      'Tìm hiểu cách AuraWallpaper dùng Rust, MPV và cấu hình phát để quản lý tài nguyên hình nền động trên Windows.',
    ],
  },
  download: {
    en: [
      'Download',
      'Browse available AuraWallpaper installers by operating system and version, with SHA-256 checksums and installation help.',
    ],
    vi: [
      'Tải xuống',
      'Xem các bộ cài AuraWallpaper theo hệ điều hành và phiên bản, kèm mã SHA-256 và hướng dẫn cài đặt.',
    ],
  },
  docs: {
    en: [
      'Documentation',
      'Learn how to install AuraWallpaper, import a wallpaper, manage displays and tune playback on Windows.',
    ],
    vi: [
      'Tài liệu',
      'Tìm hiểu cách cài AuraWallpaper, nhập hình nền, chọn màn hình và điều chỉnh trình phát trên Windows.',
    ],
  },
  changelog: {
    en: [
      'Changelog',
      'Follow AuraWallpaper desktop preview changes and current Windows installer release notes.',
    ],
    vi: [
      'Nhật ký thay đổi',
      'Theo dõi thay đổi của các bản AuraWallpaper Desktop thử nghiệm và ghi chú bộ cài Windows.',
    ],
  },
  faq: {
    en: [
      'Frequently asked questions',
      'Answers about AuraWallpaper’s Windows support, video wallpapers, gaming, offline use and installation.',
    ],
    vi: [
      'Câu hỏi thường gặp',
      'Giải đáp về hỗ trợ Windows, hình nền video, chế độ chơi game, sử dụng ngoại tuyến và cài đặt AuraWallpaper.',
    ],
  },
  about: {
    en: [
      'About',
      'Learn what AuraWallpaper is building for the Windows desktop and where the preview stands today.',
    ],
    vi: [
      'Giới thiệu',
      'Tìm hiểu mục tiêu của AuraWallpaper dành cho desktop Windows và tình trạng bản thử nghiệm hiện tại.',
    ],
  },
  privacy: {
    en: [
      'Privacy',
      'How the AuraWallpaper website and desktop preview handle local settings, files and optional network connections.',
    ],
    vi: [
      'Quyền riêng tư',
      'Cách website và bản thử nghiệm AuraWallpaper Desktop xử lý tùy chọn, tệp cục bộ và các kết nối mạng tùy chọn.',
    ],
  },
  licenses: {
    en: [
      'Third-party licenses',
      'See the licensing notes for AuraWallpaper’s sample art, desktop dependencies and media tools.',
    ],
    vi: [
      'Giấy phép bên thứ ba',
      'Xem thông tin giấy phép của hình mẫu, thư viện Desktop và công cụ xử lý media của AuraWallpaper.',
    ],
  },
  blog: {
    en: [
      'Blog',
      'Read practical guides on static and animated wallpapers, Windows customization and playback settings.',
    ],
    vi: [
      'Bài viết',
      'Đọc hướng dẫn thực tế về hình nền tĩnh, hình nền động, tùy biến Windows và cấu hình phát.',
    ],
  },
  'release-prep': {
    en: [
      'Prepare a release',
      'Generate AuraWallpaper release metadata from a Windows installer on your own device.',
    ],
    vi: [
      'Chuẩn bị bản phát hành',
      'Tạo metadata phát hành AuraWallpaper từ bộ cài Windows ngay trên thiết bị của bạn.',
    ],
  },
} satisfies Record<string, Localized<[string, string]>>

export type Page = keyof typeof pages

export const navigation: Page[] = [
  'features',
  'showcase',
  'performance',
  'docs',
  'changelog',
]

export const home = {
  en: {
    heading: ['Bring your desktop', 'to life.'],
    platform: 'DESIGNED FOR WINDOWS',
    intro:
      'Turn the desktop you see every day into a space that feels like yours. Use your own images and videos, with playback controls that fit the way you work and play.',
    download: 'Download AuraWallpaper',
    explore: 'Explore features',
    capability: 'Static & live wallpapers',
    highlights: 'Made for the way you use Windows.',
    highlightIntro:
      'Choose what you see and when it moves. Your library and playback settings stay under your control.',
    showcase: 'Get to know AuraWallpaper.',
    showcaseIntro:
      'Explore the tools for building a wallpaper collection and managing playback.',
    gallery: 'Find a look that feels like you.',
    galleryIntro:
      'Browse AuraWallpaper’s built-in landscapes and original artwork made for the gallery.',
    performance: 'Motion when you want it.',
    performanceIntro:
      'The Rust core manages MPV and applies playback policies independently of the management window. Close the window to release the WebView while the tray stays available.',
    how: 'From download to desktop.',
    steps: [
      'Get an approved installer',
      'Install on Windows',
      'Import or select a wallpaper',
      'Choose a display and apply',
      'Tune playback in Performance',
    ],
    local: 'Your library stays with you.',
    localIntro:
      'Manage your files and preferences on your PC. The local wallpaper workflow works without an account. Discovery and direct downloads are optional network features.',
    final: 'Your desktop deserves an upgrade.',
    finalIntro:
      'Give your desktop a new look, with control over when your wallpaper plays.',
    docs: 'Read the documentation',
  },
  vi: {
    heading: ['Đánh thức', 'desktop của bạn.'],
    platform: 'DÀNH CHO WINDOWS',
    intro:
      'Biến màn hình bạn nhìn mỗi ngày thành không gian của riêng mình. Dùng ảnh và video cá nhân, rồi điều chỉnh cách phát theo lúc làm việc hoặc chơi game.',
    download: 'Tải AuraWallpaper',
    explore: 'Khám phá tính năng',
    capability: 'Hình nền tĩnh và động',
    highlights: 'Phù hợp với cách bạn dùng Windows.',
    highlightIntro:
      'Chọn hình nền và thời điểm phát. Bạn kiểm soát thư viện lẫn các tùy chọn phát.',
    showcase: 'Làm quen với AuraWallpaper.',
    showcaseIntro:
      'Khám phá các công cụ để xây dựng bộ sưu tập và quản lý cách phát hình nền.',
    gallery: 'Tìm phong cách của riêng bạn.',
    galleryIntro:
      'Khám phá phong cảnh có sẵn trong AuraWallpaper và những hình nền được tạo riêng cho website.',
    performance: 'Chuyển động đúng lúc.',
    performanceIntro:
      'Lõi Rust quản lý MPV và áp dụng chính sách phát độc lập với cửa sổ quản lý. Khi bạn đóng cửa sổ, WebView được giải phóng và ứng dụng vẫn ở khay hệ thống.',
    how: 'Từ bộ cài đến desktop.',
    steps: [
      'Tải bộ cài đã được duyệt',
      'Cài trên Windows',
      'Nhập hoặc chọn hình nền',
      'Chọn màn hình và áp dụng',
      'Điều chỉnh trong Hiệu năng',
    ],
    local: 'Thư viện nằm trên máy của bạn.',
    localIntro:
      'Quản lý tệp và tùy chọn ngay trên máy. Bạn có thể dùng hình nền cục bộ mà không cần tài khoản. Khám phá nguồn và tải qua liên kết là các chức năng mạng tùy chọn.',
    final: 'Đổi diện mạo cho desktop.',
    finalIntro: 'Làm mới màn hình và tự chọn khi nào hình nền động được phát.',
    docs: 'Đọc tài liệu',
  },
} satisfies Localized<Record<string, string | string[]>>

export const features = [
  {
    icon: 'film',
    slug: 'live-wallpaper',
    status: 'experimental',
    title: { en: 'Live wallpapers', vi: 'Hình nền động' },
    copy: {
      en: 'Use your own video with MPV playback and a static fallback when the native host or decoder fails.',
      vi: 'Dùng video của bạn với MPV và hình tĩnh dự phòng khi cửa sổ native hoặc bộ giải mã gặp lỗi.',
    },
  },
  {
    icon: 'activity',
    slug: 'performance-settings',
    status: 'available',
    title: { en: 'Playback that adapts', vi: 'Tùy chỉnh cách phát' },
    copy: {
      en: 'Choose Eco, Balanced, Quality or Custom. Monitor CPU and memory for the core, player and management interface.',
      vi: 'Chọn Eco, Balanced, Quality hoặc Custom. Xem CPU và bộ nhớ của lõi, trình phát và giao diện quản lý.',
    },
  },
  {
    icon: 'layers',
    slug: 'wallpaper-library',
    status: 'available',
    title: { en: 'Your local library', vi: 'Thư viện cục bộ' },
    copy: {
      en: 'Import media, search your collection, save favorites and revisit recently used wallpapers.',
      vi: 'Nhập tệp, tìm trong bộ sưu tập, lưu mục yêu thích và mở lại hình nền dùng gần đây.',
    },
  },
  {
    icon: 'gamepad',
    slug: 'game-mode',
    status: 'available',
    title: { en: 'Manual Game Mode', vi: 'Chế độ chơi game thủ công' },
    copy: {
      en: 'Toggle Game Mode to release the live player while you play. Turn it off when you want playback back.',
      vi: 'Bật Game Mode để giải phóng trình phát lúc chơi. Tắt chế độ khi bạn muốn phát lại.',
    },
  },
  {
    icon: 'monitor',
    slug: 'multi-monitor',
    status: 'experimental',
    title: { en: 'Per-display targeting', vi: 'Chọn màn hình đích' },
    copy: {
      en: 'Pick the destination display when applying wallpaper. Advanced policies per display are planned.',
      vi: 'Chọn màn hình đích khi áp dụng hình nền. Chính sách riêng cho từng màn hình đang được lên kế hoạch.',
    },
  },
  {
    icon: 'chip',
    slug: 'video-optimization',
    status: 'experimental',
    title: { en: 'Hardware decoding', vi: 'Giải mã phần cứng' },
    copy: {
      en: 'MPV can use available hardware decoding. Eco and Balanced can choose smaller variants when decoding uses the CPU.',
      vi: 'MPV có thể giải mã bằng phần cứng tương thích. Eco và Balanced có thể dùng video nhẹ hơn khi phải giải mã bằng CPU.',
    },
  },
  {
    icon: 'image',
    slug: 'static-wallpaper',
    status: 'available',
    title: { en: 'Static wallpapers', vi: 'Hình nền tĩnh' },
    copy: {
      en: 'Apply a local image through the Windows wallpaper API and choose how it fits the display.',
      vi: 'Dùng API Windows để đặt ảnh cục bộ và chọn cách ảnh vừa với màn hình.',
    },
  },
  {
    icon: 'list',
    slug: 'playlists',
    status: 'experimental',
    title: { en: 'Playlists & day/night', vi: 'Danh sách phát và ngày đêm' },
    copy: {
      en: 'Rotate your collection on an interval or configure a day/night pair.',
      vi: 'Luân phiên hình nền theo khoảng thời gian hoặc chọn một cặp hình nền ngày và đêm.',
    },
  },
  {
    icon: 'shield',
    slug: 'system-tray',
    status: 'available',
    title: { en: 'Windows tray', vi: 'Khay hệ thống Windows' },
    copy: {
      en: 'Close the window to release WebView2. Reopen AuraWallpaper or manage playback from the tray.',
      vi: 'Đóng cửa sổ để giải phóng WebView2. Mở lại AuraWallpaper hoặc điều khiển phát từ khay hệ thống.',
    },
  },
] as const

export const statusLabels = {
  available: { en: 'Available in preview', vi: 'Có trong bản thử nghiệm' },
  experimental: { en: 'Experimental', vi: 'Thử nghiệm' },
  planned: { en: 'Planned', vi: 'Đã lên kế hoạch' },
} as const

export const faqs = [
  {
    en: [
      'What is AuraWallpaper?',
      'AuraWallpaper is a Windows desktop app for managing local images and videos as wallpapers.',
    ],
    vi: [
      'AuraWallpaper là gì?',
      'AuraWallpaper là ứng dụng Windows để quản lý ảnh và video cục bộ làm hình nền.',
    ],
  },
  {
    en: [
      'Is AuraWallpaper free?',
      'A public pricing policy has yet to be announced.',
    ],
    vi: [
      'AuraWallpaper có miễn phí không?',
      'Chính sách giá công khai chưa được công bố.',
    ],
  },
  {
    en: [
      'Which Windows versions are supported?',
      'The preview targets Windows 10 and 11 x64 and uses Microsoft Edge WebView2. Cross-version acceptance is ongoing.',
    ],
    vi: [
      'AuraWallpaper hỗ trợ Windows nào?',
      'Bản thử nghiệm hướng đến Windows 10 và 11 x64, sử dụng Microsoft Edge WebView2. Việc kiểm thử trên nhiều bản Windows đang tiếp tục.',
    ],
  },
  {
    en: [
      'Do I need a dedicated graphics card?',
      'A dedicated GPU is not a requirement stated by the project. Decoder support and performance depend on your graphics hardware, driver and video codec.',
    ],
    vi: [
      'Có cần card đồ họa rời không?',
      'Dự án chưa đặt yêu cầu card đồ họa rời. Khả năng giải mã và hiệu năng phụ thuộc phần cứng đồ họa, driver và codec video.',
    ],
  },
  {
    en: [
      'How much RAM do live wallpapers use?',
      'The working set depends on the video, decoder and active displays. Use Performance to observe your own configuration.',
    ],
    vi: [
      'Hình nền động dùng bao nhiêu RAM?',
      'Lượng RAM phụ thuộc video, bộ giải mã và số màn hình đang phát. Dùng mục Hiệu năng để quan sát cấu hình của bạn.',
    ],
  },
  {
    en: [
      'Will playback affect gaming FPS?',
      'Gaming impact has not been measured across systems. You can toggle Game Mode to release the live wallpaper player.',
    ],
    vi: [
      'Hình nền động có ảnh hưởng FPS không?',
      'Ảnh hưởng khi chơi game chưa được đo trên nhiều cấu hình. Bạn có thể bật Game Mode để giải phóng trình phát hình nền.',
    ],
  },
  {
    en: [
      'Can I use my own video?',
      'Yes. The Windows 1.0.0 installer includes the video tools. Import a supported local video and apply it to a display.',
    ],
    vi: [
      'Tôi có thể dùng video của mình không?',
      'Có. Bộ cài Windows 1.0.0 tích hợp sẵn các công cụ video. Hãy nhập video cục bộ được hỗ trợ rồi áp dụng cho màn hình.',
    ],
  },
  {
    en: [
      'Does it work offline?',
      'The local library and wallpaper features work offline after installation. Provider links and direct downloads need a connection.',
    ],
    vi: [
      'Ứng dụng có chạy ngoại tuyến không?',
      'Thư viện và hình nền cục bộ dùng được ngoại tuyến sau khi cài ứng dụng. Liên kết nhà cung cấp và chức năng tải cần mạng.',
    ],
  },
  {
    en: [
      'How do I turn on Game Mode?',
      'Open Performance and toggle Game Mode, or use the equivalent action from the tray menu.',
    ],
    vi: [
      'Bật Game Mode thế nào?',
      'Mở mục Hiệu năng và bật Game Mode, hoặc dùng lệnh tương ứng trong menu khay hệ thống.',
    ],
  },
  {
    en: [
      'How do I uninstall the app?',
      'Exit AuraWallpaper from the tray, then use Windows Settings → Apps to uninstall it.',
    ],
    vi: [
      'Gỡ cài đặt bằng cách nào?',
      'Thoát AuraWallpaper từ khay hệ thống, rồi mở Cài đặt Windows → Ứng dụng để gỡ cài đặt.',
    ],
  },
] satisfies Localized<[string, string]>[]
