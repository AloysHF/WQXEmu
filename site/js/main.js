// ===== Internationalization =====
const translations = {
    zh: {
        pageTitle: 'WQXEmu - 文曲星电子词典模拟器',
        skipToContent: '跳转到主要内容',
        navModels: '机型',
        navFeatures: '特性',
        navArchitecture: '架构',
        navQuickStart: '快速开始',
        navPlay: '在线试玩',
        heroBadge: 'Rust 编写 · 低级仿真',
        heroCalligraphy: '文曲星',
        heroSubtitle: '模拟器',
        heroDesc: '以 Rust 编写的文曲星电子词典模拟器，采用低级仿真(LLE)技术运行真实固件。<br>支持 NC1020、PC1000、CC800、CC880、NC2000、NC2600C、NC3000、TC1000、TC1000S、TC808、TC800、PC530、GP150、GP160、PC505、PC506、PC1010、PC1300、PC2300 十九款机型；另提供 TC806、CC100、CC180、CC300、CC360、NC360、PC1000A、PC110、PC120、PC200、PC220、PC260、PC270、PC500、PC560、PC700 共 16 款机型的外观预览（仅机壳与键盘，LCD 显示该机型尚未支持）。',
        btnPlay: '在线试玩',
        btnDownload: '下载',
        btnSource: '源码',
        playBadge: '浏览器直接运行',
        playTitle: '在线试玩',
        playDesc: '选择一个固件 ZIP，EmulatorJS 会在浏览器中启动 WQXEmu WebAssembly 核心，无需安装。支持键盘、手柄与手机触屏，文件不会离开你的设备。',
        playButton: '进入在线试玩',
        statModels: '款机型',
        statCPU: 'CPU',
        statLCD: 'LCD',
        statTests: '测试',
        scrollHint: '向下探索',
        aboutTitle: '何为文曲星？',
        aboutDesc: '文曲星是中国金远见公司生产的系列电子词典，自1990年代末起风靡全国。它不仅是一台词典，更是无数80、90后的青春记忆——<br><br>在那个智能手机尚未普及的年代，文曲星承载了我们的课堂笔记、课间游戏、和对编程的最初探索。',
        flowDevice: '文曲星硬件',
        flowDump: '固件 Dump',
        flowEmu: 'WQXEmu',
        flowPlay: '重温经典',
        modelsTitle: '支持机型',
        modelsSubtitle: '19 款机型可加载固件，另附 16 款机型的外观预览（暂无固件模拟）',
        statusWorking: '正常运行',
        nc1020Desc: '经典机型，启动到主菜单，键盘和 NOR 正常工作',
        pc1000Desc: '启动到主菜单，键盘和 NOR 正常工作',
        cc800Desc: 'CC800 可进入主菜单。',
        cc880Desc: '独立外壳，已验证日历、英汉查词和待机唤醒。暂不支持应用导入。',
        nc2000Desc: '支持时钟、应用列表导航和待机唤醒',
        nc2600cDesc: '启动到主菜单，应用列表与待机唤醒正常工作',
        nc3000Desc: '启动到时钟界面，待机/唤醒功能正常',
        statusPartial: '部分支持',
        statusPreview: '界面预览',
        tc1000Desc: '启动到主菜单，键盘和 NOR/NAND 正常工作',
        tc1000sDesc: '支持 obj.bin 和 nd.bin，按 N 保留资料，校验后按电源进入主菜单',
        tc808Desc: '桌面固件已验证首次启动、英汉词典和待机唤醒',
        tc800Desc: '启动到主菜单，16 级灰阶 LCD 与 8×8 键盘正常工作',
        tc806Desc: '整机外壳与键盘预览，LCD 显示该机型尚未支持',
        pc530Desc: '支持日历、英汉查词、键盘输入和待机唤醒',
        gp150Desc: '启动到图标菜单。已验证方向键和词典菜单，暂不支持触控及应用导入。',
        gp160Desc: '开机例句按 Esc 进入菜单，160×160 屏幕缩放到 160×80。已验证方向键和词典菜单，暂不支持触控及应用导入。',
        pc505Desc: '已验证日历、英汉查词、计算器和待机唤醒。暂不支持发音和应用导入。',
        pc506Desc: '已验证日历、英汉查词、计算器和休眠唤醒，暂不支持应用导入及列表。',
        pc1010Desc: '启动到主菜单，键盘、热键和词典/名片界面可用；暂不支持应用导入',
        pc1300Desc: '按 N 保留数据，进入日历。已验证英汉词典输入和休眠唤醒，暂不支持应用导入及列表。',
        pc2300Desc: '按 N 保留数据，进入菜单。已验证英汉词典输入和休眠唤醒，暂不支持应用导入及列表。',
        previewDesc: '整机外壳与键盘预览，LCD 显示该机型尚未支持（暂无固件模拟）',
        featuresTitle: '核心特性',
        featuresSubtitle: '精确的硬件仿真，完整的功能实现',
        featureCPUTitle: '6502/W65C02 CPU',
        featureCPUDesc: '周期精确的指令执行，完整支持 BCD 模式和所有寻址模式',
        featureLCDTitle: 'LCD 显示',
        featureLCDDesc: '160×80 像素，4 灰度级别，支持残影和格栅效果',
        featureKeyboardTitle: '键盘与手柄',
        featureKeyboardDesc: '支持多机型键盘布局，独立版和 RetroArch 共用默认手柄键位',
        featureTimerTitle: '定时器系统',
        featureTimerDesc: '多个定时器源，中断生成，RTC 实时时钟',
        featureAudioTitle: '音频系统',
        featureAudioDesc: 'SPDS104A DSP 仿真，支持音调生成和音频输出',
        featureRetroArchTitle: 'RetroArch 核心',
        featureRetroArchDesc: '在 RetroArch 中点击或触摸与独立版相同的整机键盘',
        archTitle: '技术架构',
        archSubtitle: '模块化设计，清晰的层次结构',
        archFrontend: '独立桌面前端',
        archLibretro: 'RetroArch 核心 · 共享整机界面',
        archCore: '平台无关仿真引擎',
        archMemory: '内存总线',
        archInput: '键盘输入',
        archAudio: '音频',
        archTimer: '定时器',
        archMachines: '机型实现',
        qsTitle: '快速开始',
        qsSubtitle: '几步即可运行文曲星模拟器',
        qsStep1Title: '获取固件',
        qsStep1Desc: '从文曲星硬件 dump 固件文件，或从社区获取',
        qsStep2Title: '下载 WQXEmu',
        qsStep2Desc: '从 GitHub Releases 下载对应平台的二进制文件',
        qsStep3Title: '运行模拟器',
        qsFirmwareTitle: '固件要求',
        qsTableModel: '机型',
        qsTableRequired: '必需固件',
        qsTableOptional: '可选固件',
        qsFlashImport: '导入 BIN、BAS 或 LAV，从原机菜单启动',
        buildTitle: '从源码构建',
        buildSubtitle: '需要 Rust 工具链',
        buildStandaloneTitle: '独立模式',
        buildLibretroTitle: 'Libretro 核心',
        buildLibretroNote: '编译后的核心文件可加载到 RetroArch 中使用',
        linksTitle: '相关链接',
        linkReleases: '发布版本',
        linkCI: 'CI 构建',
        footerText: 'WQXEmu — 文曲星电子词典模拟器',
        footerLicense: '采用 GNU 通用公共许可证 v3.0 或更高版本授权'
    },
    en: {
        pageTitle: 'WQXEmu - Wenquxing Emulator',
        skipToContent: 'Skip to main content',
        navModels: 'Models',
        navFeatures: 'Features',
        navArchitecture: 'Architecture',
        navQuickStart: 'Quick Start',
        navPlay: 'Play Online',
        heroBadge: 'Written in Rust · Low-Level Emulation',
        heroCalligraphy: 'Wenquxing',
        heroSubtitle: 'Emulator',
        heroDesc: 'A Wenquxing electronic dictionary emulator written in Rust, using Low-Level Emulation (LLE) to run real firmware.<br>Supports NC1020, PC1000, CC800, CC880, NC2000, NC2600C, NC3000, TC1000, TC1000S, TC808, TC800, PC530, GP150, GP160, PC505, PC506, PC1010, PC1300 and PC2300 models; also provides device-shell previews for 16 more models (TC806, CC100, CC180, CC300, CC360, NC360, PC1000A, PC110, PC120, PC200, PC220, PC260, PC270, PC500, PC560, PC700) whose LCD reports that the model is not supported yet.',
        btnPlay: 'Play Online',
        btnDownload: 'Download',
        btnSource: 'Source',
        playBadge: 'Runs in your browser',
        playTitle: 'Play Online',
        playDesc: 'Pick a firmware ZIP and EmulatorJS boots the WQXEmu WebAssembly core in your browser — no install required. Keyboard, gamepad and touch controls are supported, and your files never leave the device.',
        playButton: 'Open Online Play',
        statModels: 'Models',
        statCPU: 'CPU',
        statLCD: 'LCD',
        statTests: 'Tests',
        scrollHint: 'Scroll to explore',
        aboutTitle: 'What is Wenquxing?',
        aboutDesc: 'Wenquxing is a series of electronic dictionaries produced by China\'s Gold Vision Company, which became popular nationwide since the late 1990s. It\'s not just a dictionary, but a cherished memory for countless people born in the 80s and 90s—<br><br>In an era before smartphones became ubiquitous, Wenquxing carried our class notes, recess games, and first explorations into programming.',
        flowDevice: 'Wenquxing HW',
        flowDump: 'Firmware Dump',
        flowEmu: 'WQXEmu',
        flowPlay: 'Relive Classics',
        modelsTitle: 'Supported Models',
        modelsSubtitle: 'Firmware support for 19 models, plus shell previews for 16 more models',
        statusWorking: 'Working',
        nc1020Desc: 'Classic model, boots to menu, keyboard and NOR work',
        pc1000Desc: 'Boots to menu, keyboard and NOR work',
        cc800Desc: 'CC800 boots to the menu.',
        cc880Desc: 'Dedicated shell with calendar, dictionary lookup and standby/wake tested. App import is unavailable.',
        nc2000Desc: 'Clock, application list navigation and standby/wake',
        nc2600cDesc: 'Boots to menu, application list navigation and standby/wake work',
        nc3000Desc: 'Boots to clock screen, standby/wake works',
        statusPartial: 'Partial',
        statusPreview: 'Shell Preview',
        tc1000Desc: 'Boots to menu, keyboard and NOR/NAND work',
        tc1000sDesc: 'With obj.bin and nd.bin, press N to keep data, then power after verification to open the menu',
        tc808Desc: 'Desktop firmware tested through first boot, dictionary lookup and standby/wake',
        tc800Desc: 'Boots to menu, 16-level grayscale LCD and 8x8 keyboard work',
        tc806Desc: 'Device shell and keyboard preview; the LCD reports that the model is not supported yet',
        pc530Desc: 'Calendar, English dictionary, keyboard input and standby wake',
        gp150Desc: 'Boots to the icon menu. Navigation and dictionary menus tested. No touch input or application import.',
        gp160Desc: 'Press Esc at the opening sentence to reach the menu. The 160×160 LCD is downsampled to 160×80. Navigation and dictionary menus tested. No touch input or application import.',
        pc505Desc: 'Calendar, dictionary, calculator and standby/wake tested. Speech and app import unavailable.',
        pc506Desc: 'Calendar, English dictionary lookup, calculator and standby/wake tested. No application import or listing.',
        pc1010Desc: 'Boots to the menu; keypad, hotkeys and dictionary/name-card screens work; application import is not supported',
        pc1300Desc: 'Press N to keep data and open the calendar. English dictionary input and standby/wake tested. No application import or listing.',
        pc2300Desc: 'Press N to keep data and open the menu. English dictionary input and standby/wake tested. No application import or listing.',
        previewDesc: 'Device shell and keyboard preview only; the LCD reports that the model is not supported yet and native emulation is not available',
        featuresTitle: 'Core Features',
        featuresSubtitle: 'Precise hardware emulation with complete functionality',
        featureCPUTitle: '6502/W65C02 CPU',
        featureCPUDesc: 'Cycle-accurate instruction execution with full BCD mode and addressing mode support',
        featureLCDTitle: 'LCD Display',
        featureLCDDesc: '160×80 pixels, 4 grayscale levels, with ghosting and grid effects',
        featureKeyboardTitle: 'Keyboard and Gamepad',
        featureKeyboardDesc: 'Model-specific key layouts and shared default gamepad bindings for the standalone app and RetroArch',
        featureTimerTitle: 'Timer System',
        featureTimerDesc: 'Multiple timer sources, interrupt generation, RTC real-time clock',
        featureAudioTitle: 'Audio System',
        featureAudioDesc: 'SPDS104A DSP emulation with tone generation and audio output',
        featureRetroArchTitle: 'RetroArch Core',
        featureRetroArchDesc: 'Click or tap the same virtual device keypad in RetroArch and the standalone app',
        archTitle: 'Architecture',
        archSubtitle: 'Modular design with clear layer structure',
        archFrontend: 'Standalone Desktop',
        archLibretro: 'RetroArch core with shared device UI',
        archCore: 'Platform-Independent Engine',
        archMemory: 'Memory Bus',
        archInput: 'Keyboard Input',
        archAudio: 'Audio',
        archTimer: 'Timer',
        archMachines: 'Machine Impls',
        qsTitle: 'Quick Start',
        qsSubtitle: 'Run the emulator in a few steps',
        qsStep1Title: 'Get Firmware',
        qsStep1Desc: 'Dump firmware from Wenquxing hardware, or obtain from community',
        qsStep2Title: 'Download WQXEmu',
        qsStep2Desc: 'Download the binary for your platform from GitHub Releases',
        qsStep3Title: 'Run Emulator',
        qsFirmwareTitle: 'Firmware Requirements',
        qsTableModel: 'Model',
        qsTableRequired: 'Required',
        qsTableOptional: 'Optional',
        qsFlashImport: 'Import BIN, BAS, or LAV and launch it from the device menu',
        buildTitle: 'Build from Source',
        buildSubtitle: 'Requires Rust toolchain',
        buildStandaloneTitle: 'Standalone Mode',
        buildLibretroTitle: 'Libretro Core',
        buildLibretroNote: 'The compiled core can be loaded into RetroArch',
        linksTitle: 'Related Links',
        linkReleases: 'Releases',
        linkCI: 'CI Builds',
        footerText: 'WQXEmu — Wenquxing Electronic Dictionary Emulator',
        footerLicense: 'Licensed under the GNU General Public License v3.0 or later'
    }
};

let currentLang = 'zh';

function setLanguage(lang) {
    currentLang = lang;
    document.documentElement.lang = lang === 'zh' ? 'zh-CN' : 'en';

    // Update page title
    const pageTitle = document.getElementById('pageTitle');
    if (pageTitle && translations[lang].pageTitle) {
        pageTitle.textContent = translations[lang].pageTitle;
    }

    // Update all elements with data-i18n attribute
    document.querySelectorAll('[data-i18n]').forEach(el => {
        const key = el.getAttribute('data-i18n');
        if (translations[lang][key]) {
            el.innerHTML = translations[lang][key];
        }
    });
}

// ===== Ink Wash Canvas Animation =====
class InkParticle {
    constructor(canvas) {
        this.canvas = canvas;
        this.reset();
    }

    reset() {
        this.x = Math.random() * this.canvas.width;
        this.y = Math.random() * this.canvas.height;
        this.size = Math.random() * 3 + 1;
        this.speedX = (Math.random() - 0.5) * 0.5;
        this.speedY = (Math.random() - 0.5) * 0.5;
        this.opacity = Math.random() * 0.3 + 0.1;
        this.life = Math.random() * 200 + 100;
        this.maxLife = this.life;
        this.hue = Math.random() > 0.7 ? 0 : 210; // Red or blue ink
    }

    update() {
        this.x += this.speedX;
        this.y += this.speedY;
        this.life--;

        // Ink diffusion effect
        this.size += 0.02;
        this.opacity *= 0.998;

        if (this.life <= 0 || this.opacity < 0.01) {
            this.reset();
        }

        // Wrap around
        if (this.x < 0) this.x = this.canvas.width;
        if (this.x > this.canvas.width) this.x = 0;
        if (this.y < 0) this.y = this.canvas.height;
        if (this.y > this.canvas.height) this.y = 0;
    }

    draw(ctx) {
        ctx.beginPath();
        ctx.arc(this.x, this.y, this.size, 0, Math.PI * 2);
        ctx.fillStyle = `hsla(${this.hue}, 60%, 30%, ${this.opacity})`;
        ctx.fill();
    }
}

function initInkCanvas() {
    const canvas = document.getElementById('inkCanvas');
    if (!canvas) return;

    const ctx = canvas.getContext('2d');
    const particles = [];
    const particleCount = 50;

    function resize() {
        canvas.width = canvas.offsetWidth;
        canvas.height = canvas.offsetHeight;
    }

    resize();
    window.addEventListener('resize', resize);

    // Create particles
    for (let i = 0; i < particleCount; i++) {
        particles.push(new InkParticle(canvas));
    }

    // Draw ink strokes
    function drawInkStroke(ctx, x, y, length, angle) {
        ctx.save();
        ctx.translate(x, y);
        ctx.rotate(angle);
        ctx.beginPath();
        ctx.moveTo(0, 0);

        // Organic stroke shape
        const cp1x = length * 0.3;
        const cp1y = Math.random() * 20 - 10;
        const cp2x = length * 0.7;
        const cp2y = Math.random() * 20 - 10;

        ctx.bezierCurveTo(cp1x, cp1y, cp2x, cp2y, length, 0);
        ctx.strokeStyle = 'rgba(30, 58, 95, 0.15)';
        ctx.lineWidth = Math.random() * 3 + 1;
        ctx.lineCap = 'round';
        ctx.stroke();
        ctx.restore();
    }

    // Draw some static ink strokes
    for (let i = 0; i < 5; i++) {
        drawInkStroke(
            ctx,
            Math.random() * canvas.width,
            Math.random() * canvas.height,
            Math.random() * 200 + 100,
            Math.random() * Math.PI
        );
    }

    function animate() {
        ctx.clearRect(0, 0, canvas.width, canvas.height);

        // Draw subtle gradient background
        const gradient = ctx.createRadialGradient(
            canvas.width * 0.3, canvas.height * 0.3, 0,
            canvas.width * 0.3, canvas.height * 0.3, canvas.width * 0.7
        );
        gradient.addColorStop(0, 'rgba(30, 58, 95, 0.1)');
        gradient.addColorStop(1, 'rgba(15, 15, 26, 0)');
        ctx.fillStyle = gradient;
        ctx.fillRect(0, 0, canvas.width, canvas.height);

        // Update and draw particles
        particles.forEach(p => {
            p.update();
            p.draw(ctx);
        });

        // Draw connecting lines between nearby particles
        for (let i = 0; i < particles.length; i++) {
            for (let j = i + 1; j < particles.length; j++) {
                const dx = particles[i].x - particles[j].x;
                const dy = particles[i].y - particles[j].y;
                const dist = Math.sqrt(dx * dx + dy * dy);

                if (dist < 100) {
                    ctx.beginPath();
                    ctx.moveTo(particles[i].x, particles[i].y);
                    ctx.lineTo(particles[j].x, particles[j].y);
                    ctx.strokeStyle = `rgba(199, 75, 80, ${0.1 * (1 - dist / 100)})`;
                    ctx.lineWidth = 0.5;
                    ctx.stroke();
                }
            }
        }

        requestAnimationFrame(animate);
    }

    animate();
}

// ===== Device Showcase =====
function initDeviceShowcase() {
    const showcase = document.getElementById('deviceShowcase');
    if (!showcase) return;

    const images = showcase.querySelectorAll('.device-img');
    const dots = document.querySelectorAll('.device-dot');
    let currentIndex = 0;
    let interval;

    function showDevice(index) {
        images.forEach(img => img.classList.remove('active'));
        dots.forEach(dot => dot.classList.remove('active'));

        images[index].classList.add('active');
        dots[index].classList.add('active');
        currentIndex = index;
    }

    function nextDevice() {
        showDevice((currentIndex + 1) % images.length);
    }

    // Auto-rotate
    interval = setInterval(nextDevice, 3000);

    // Click handlers
    dots.forEach((dot, index) => {
        dot.addEventListener('click', () => {
            clearInterval(interval);
            showDevice(index);
            interval = setInterval(nextDevice, 3000);
        });
    });

    // Touch support
    let touchStartX = 0;
    showcase.addEventListener('touchstart', (e) => {
        touchStartX = e.touches[0].clientX;
        clearInterval(interval);
    });

    showcase.addEventListener('touchend', (e) => {
        const touchEndX = e.changedTouches[0].clientX;
        const diff = touchStartX - touchEndX;

        if (Math.abs(diff) > 50) {
            if (diff > 0) {
                showDevice((currentIndex + 1) % images.length);
            } else {
                showDevice((currentIndex - 1 + images.length) % images.length);
            }
        }

        interval = setInterval(nextDevice, 3000);
    });
}

// ===== Scroll Animations =====
function initScrollAnimations() {
    const observerOptions = {
        threshold: 0.1,
        rootMargin: '0px 0px -50px 0px'
    };

    const observer = new IntersectionObserver((entries) => {
        entries.forEach(entry => {
            if (entry.isIntersecting) {
                entry.target.classList.add('visible');
                observer.unobserve(entry.target);
            }
        });
    }, observerOptions);

    // Add fade-in class to elements
    const animateElements = document.querySelectorAll(
        '.model-card, .feature-card, .qs-card, .build-card, .link-card, .about-grid, .arch-diagram'
    );

    animateElements.forEach((el, index) => {
        el.classList.add('fade-in');
        el.style.transitionDelay = `${index % 3 * 0.1}s`;
        observer.observe(el);
    });
}

// ===== Navigation =====
function initNavigation() {
    const nav = document.getElementById('nav');
    const mobileToggle = document.getElementById('mobileToggle');
    const navLinks = document.querySelector('.nav-links');

    // Scroll effect
    window.addEventListener('scroll', () => {
        if (window.scrollY > 50) {
            nav.classList.add('scrolled');
        } else {
            nav.classList.remove('scrolled');
        }
    });

    // Mobile toggle
    if (mobileToggle && navLinks) {
        mobileToggle.addEventListener('click', () => {
            navLinks.classList.toggle('active');
            mobileToggle.classList.toggle('active');
        });

        // Close on link click
        navLinks.querySelectorAll('a').forEach(link => {
            link.addEventListener('click', () => {
                navLinks.classList.remove('active');
                mobileToggle.classList.remove('active');
            });
        });
    }

    // Smooth scroll for anchor links
    document.querySelectorAll('a[href^="#"]').forEach(anchor => {
        anchor.addEventListener('click', function(e) {
            e.preventDefault();
            const target = document.querySelector(this.getAttribute('href'));
            if (target) {
                target.scrollIntoView({
                    behavior: 'smooth',
                    block: 'start'
                });
            }
        });
    });
}

// ===== Language Toggle =====
function initLanguageToggle() {
    const toggle = document.getElementById('langToggle');
    if (!toggle) return;

    // Check saved preference
    const savedLang = localStorage.getItem('wqxemu-lang');
    if (savedLang) {
        setLanguage(savedLang);
    }

    toggle.addEventListener('click', () => {
        const newLang = currentLang === 'zh' ? 'en' : 'zh';
        setLanguage(newLang);
        localStorage.setItem('wqxemu-lang', newLang);
    });
}

// ===== Parallax Effect =====
function initParallax() {
    const hero = document.querySelector('.hero');
    if (!hero) return;

    window.addEventListener('scroll', () => {
        const scrolled = window.pageYOffset;
        const rate = scrolled * -0.3;
        hero.style.backgroundPositionY = `${rate}px`;
    });
}

// ===== Initialize =====
document.addEventListener('DOMContentLoaded', () => {
    initInkCanvas();
    initDeviceShowcase();
    initScrollAnimations();
    initNavigation();
    initLanguageToggle();
    initParallax();
});
