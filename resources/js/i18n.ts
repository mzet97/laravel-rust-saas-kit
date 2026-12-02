export type Locale = 'en-US' | 'pt-BR' | 'es-ES';

export const locales: { id: Locale; label: string }[] = [
    { id: 'en-US', label: 'English' },
    { id: 'pt-BR', label: 'Português' },
    { id: 'es-ES', label: 'Español' },
];

const dict = {
    'en-US': {
        tagline: 'Build your next SaaS with Rust, without rebuilding the foundations.',
        features: 'Features',
        pricing: 'Pricing',
        docs: 'Docs',
        demo: 'Demo',
        earlyAccess: 'Join Early Access',
        viewDemo: 'View live demo',
        dashboard: 'Dashboard',
        welcomeBack: 'Welcome back',
        yourProjects: 'Your projects',
        manageProjects: 'Manage projects',
        noProjects: 'No projects yet.',
        createOne: 'Create one',
        organizations: 'Organizations',
        projects: 'Projects',
        create: 'Create',
        newProjectName: 'New project name',
        exampleModule: 'Example module — removable without affecting the SaaS foundation.',
    },
    'pt-BR': {
        tagline: 'Construa seu próximo SaaS com Rust, sem reconstruir as fundações.',
        features: 'Recursos',
        pricing: 'Preços',
        docs: 'Docs',
        demo: 'Demo',
        earlyAccess: 'Entrar no Early Access',
        viewDemo: 'Ver a demo ao vivo',
        dashboard: 'Painel',
        welcomeBack: 'Bem-vindo de volta',
        yourProjects: 'Seus projetos',
        manageProjects: 'Gerenciar projetos',
        noProjects: 'Nenhum projeto ainda.',
        createOne: 'Criar um',
        organizations: 'Organizações',
        projects: 'Projetos',
        create: 'Criar',
        newProjectName: 'Nome do novo projeto',
        exampleModule: 'Módulo de exemplo — removível sem afetar a fundação SaaS.',
    },
    'es-ES': {
        tagline: 'Construye tu próximo SaaS con Rust, sin reconstruir los cimientos.',
        features: 'Funciones',
        pricing: 'Precios',
        docs: 'Docs',
        demo: 'Demo',
        earlyAccess: 'Unirse al Early Access',
        viewDemo: 'Ver la demo en vivo',
        dashboard: 'Panel',
        welcomeBack: 'Bienvenido de nuevo',
        yourProjects: 'Tus proyectos',
        manageProjects: 'Gestionar proyectos',
        noProjects: 'Aún no hay proyectos.',
        createOne: 'Crear uno',
        organizations: 'Organizaciones',
        projects: 'Proyectos',
        create: 'Crear',
        newProjectName: 'Nombre del nuevo proyecto',
        exampleModule: 'Módulo de ejemplo — extraíble sin afectar la base SaaS.',
    },
} as const;

export type MessageKey = keyof (typeof dict)['en-US'];

export function t(locale: Locale, key: MessageKey): string {
    return dict[locale][key] ?? dict['en-US'][key];
}

export function detectLocale(): Locale {
    if (typeof window === 'undefined') return 'en-US';
    const saved = window.localStorage.getItem('locale');
    if (saved === 'pt-BR' || saved === 'es-ES' || saved === 'en-US') return saved;
    const lang = window.navigator.language;
    if (lang.startsWith('pt')) return 'pt-BR';
    if (lang.startsWith('es')) return 'es-ES';
    return 'en-US';
}

export function saveLocale(locale: Locale) {
    window.localStorage.setItem('locale', locale);
    document.documentElement.lang = locale;
}

export function formatMoney(locale: Locale, minorUnits: number, currency: string): string {
    return new Intl.NumberFormat(locale, { style: 'currency', currency }).format(minorUnits / 100);
}

export function formatDate(locale: Locale, iso: string, timeZone = 'UTC'): string {
    return new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeZone }).format(new Date(iso));
}
