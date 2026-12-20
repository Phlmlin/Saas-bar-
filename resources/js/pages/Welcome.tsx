import { Head } from '@inertiajs/react';
import { ArrowRight, Check, ChevronDown, LogIn, Mail, Menu, MessageCircle, Phone, Smartphone, X } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';

import { ClosingSimulator } from '@/components/landing/ClosingSimulator';
import { DashboardPreview } from '@/components/landing/DashboardPreview';
import {
    billing,
    contact,
    demoHref,
    faq,
    features,
    hero,
    legal,
    multiSite,
    offline,
    plans,
    problems,
    product,
} from '@/components/landing/content';
import type { Point } from '@/components/landing/content';
import { BrandMark } from '@/components/ui/BrandMark';
import { ButtonLink, buttonClasses } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { cx } from '@/components/ui/cx';
import { Icon } from '@/components/ui/Icon';
import { Reveal } from '@/components/ui/Reveal';
import { formatXaf } from '@/lib/format';

const navigation = [
    { href: '#fonctionnalites', label: 'Fonctionnalités' },
    { href: '#simulation', label: 'Simulation' },
    { href: '#tarifs', label: 'Tarifs' },
    { href: '#contact', label: 'Contact' },
];

export default function Welcome() {
    return (
        <div data-theme="pilotage" className="min-h-screen overflow-x-clip bg-canvas text-ink">
            <Head title={`${product.name}, ${product.tagline.toLowerCase()}`} />
            <Header />
            <main>
                <Hero />
                <Problems />
                <Features />
                <Simulation />
                <MultiSite />
                <Offline />
                <Pricing />
                <Faq />
            </main>
            <Footer />
        </div>
    );
}

function Header() {
    const [open, setOpen] = useState(false);

    return (
        <header className="sticky top-0 z-20 border-b border-line/80 bg-surface/92 backdrop-blur-md">
            <div className="mx-auto flex h-16 max-w-6xl items-center justify-between gap-4 px-4 sm:px-6">
                <a href="#" className="flex shrink-0 items-center gap-2.5">
                    <BrandMark />
                    <span className="font-display text-base font-bold tracking-tight text-ink">{product.name}</span>
                </a>
                <nav aria-label="Navigation principale" className="hidden items-center gap-7 md:flex">
                    {navigation.map((item) => (
                        <a
                            key={item.href}
                            href={item.href}
                            className="text-sm font-medium text-ink-muted transition-colors hover:text-primary"
                        >
                            {item.label}
                        </a>
                    ))}
                </nav>
                <div className="flex items-center gap-2">
                    <div className="hidden sm:block">
                        <ButtonLink href="/login" variant="secondary" icon={LogIn}>
                            Se connecter
                        </ButtonLink>
                    </div>
                    <button
                        type="button"
                        aria-label={open ? 'Fermer le menu' : 'Ouvrir le menu'}
                        aria-expanded={open}
                        onClick={() => setOpen(!open)}
                        className={buttonClasses('ghost', 'md', 'px-2.5 md:hidden')}
                    >
                        <Icon icon={open ? X : Menu} className="size-5" />
                    </button>
                </div>
            </div>
            {open && (
                <nav
                    aria-label="Navigation mobile"
                    className="animate-panel-in border-t border-line bg-surface px-4 py-3 md:hidden"
                >
                    <ul className="flex flex-col">
                        {navigation.map((item) => (
                            <li key={item.href}>
                                <a
                                    href={item.href}
                                    onClick={() => setOpen(false)}
                                    className="block rounded-control px-2 py-3 text-sm font-medium text-ink-muted hover:bg-surface-muted hover:text-primary"
                                >
                                    {item.label}
                                </a>
                            </li>
                        ))}
                    </ul>
                    <div className="mt-2 sm:hidden">
                        <ButtonLink href="/login" variant="secondary" icon={LogIn} className="w-full">
                            Se connecter
                        </ButtonLink>
                    </div>
                </nav>
            )}
        </header>
    );
}

function DemoButton({ className }: { className?: string }) {
    return (
        <a
            href={demoHref}
            target="_blank"
            rel="noopener noreferrer"
            className={buttonClasses('primary', 'md', className)}
        >
            Demander une démo
            <Icon icon={ArrowRight} />
        </a>
    );
}

function Hero() {
    return (
        <section className="relative overflow-x-clip border-b border-line bg-[radial-gradient(ellipse_at_top_right,#e6f2ec_0%,transparent_55%),radial-gradient(ellipse_at_bottom_left,#fef3c7_0%,transparent_45%)]">
            <div className="mx-auto grid max-w-6xl items-center gap-10 px-4 py-14 sm:px-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.08fr)] lg:gap-12 lg:py-22">
                <div className="flex min-w-0 flex-col gap-6">
                    <span className="inline-flex w-fit items-center gap-2 rounded-full border border-primary/20 bg-primary-soft px-3 py-1 text-xs font-semibold text-primary">
                        <span aria-hidden="true" className="size-1.5 rounded-full bg-accent" />
                        {product.tagline}
                    </span>
                    <h1 className="text-3xl font-bold tracking-tight text-balance text-ink sm:text-4xl lg:text-5xl lg:leading-[1.12]">
                        {hero.title}
                    </h1>
                    <p className="max-w-xl text-base leading-relaxed text-ink-muted sm:text-lg">{hero.lead}</p>
                    <div className="flex flex-col gap-3 sm:flex-row">
                        <DemoButton />
                        <a href="#simulation" className={buttonClasses('secondary')}>
                            Tester la fermeture libre
                        </a>
                    </div>
                    <div className="flex flex-wrap items-center gap-x-5 gap-y-2 pt-1 text-xs font-medium text-ink-subtle">
                        <span className="inline-flex items-center gap-1.5">
                            <Icon icon={Check} className="size-3.5 text-primary" />
                            Montants en FCFA
                        </span>
                        <span className="inline-flex items-center gap-1.5">
                            <Icon icon={Check} className="size-3.5 text-primary" />
                            Airtel Money & Moov Money
                        </span>
                        <span className="inline-flex items-center gap-1.5">
                            <Icon icon={Check} className="size-3.5 text-primary" />
                            Téléphone, tablette et caisse
                        </span>
                    </div>
                </div>
                <div className="min-w-0">
                    <DashboardPreview />
                </div>
            </div>
        </section>
    );
}

function Section({
    id,
    eyebrow,
    title,
    lead,
    muted = false,
    children,
}: {
    id?: string;
    eyebrow?: string;
    title: string;
    lead?: string;
    muted?: boolean;
    children: ReactNode;
}) {
    return (
        <section id={id} className={cx('scroll-mt-16 border-b border-line', muted ? 'bg-canvas' : 'bg-surface')}>
            <div className="mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 sm:px-6 lg:py-20">
                <Reveal className="flex max-w-2xl flex-col gap-3">
                    {eyebrow && (
                        <p className="text-xs font-semibold tracking-wider text-accent-ink uppercase">{eyebrow}</p>
                    )}
                    <h2 className="text-2xl font-bold tracking-tight text-balance text-ink sm:text-3xl">{title}</h2>
                    {lead && <p className="text-base leading-relaxed text-ink-muted">{lead}</p>}
                </Reveal>
                {children}
            </div>
        </section>
    );
}

function PointCard({ point, delayMs = 0 }: { point: Point; delayMs?: number }) {
    return (
        <Reveal delayMs={delayMs} className="h-full">
            <Card className="card-lift flex h-full flex-col gap-3 p-5">
                <span className="flex size-10 items-center justify-center rounded-control bg-primary-soft text-primary">
                    <Icon icon={point.icon} className="size-5" />
                </span>
                <h3 className="text-base font-semibold text-ink">{point.title}</h3>
                <p className="text-sm leading-relaxed text-ink-muted">{point.text}</p>
            </Card>
        </Reveal>
    );
}

function Problems() {
    return (
        <Section
            eyebrow="Sur le terrain"
            title="Ce qui coûte cher à un bar chaque soir"
            lead="Sans suivi simple, les pertes passent inaperçues entre le comptoir, la caisse et la réserve."
        >
            <div className="grid gap-4 md:grid-cols-3">
                {problems.map((point, index) => (
                    <PointCard key={point.title} point={point} delayMs={index * 60} />
                ))}
            </div>
        </Section>
    );
}

function Features() {
    return (
        <Section
            id="fonctionnalites"
            muted
            eyebrow="Fonctionnalités"
            title={`Tout ce qu’il faut pour tenir votre bar dans ${product.name}`}
            lead="De la première commande au bilan du mois, chaque bouteille et chaque billet sont suivis."
        >
            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                {features.map((point, index) => (
                    <PointCard key={point.title} point={point} delayMs={(index % 3) * 50} />
                ))}
            </div>
        </Section>
    );
}

function Simulation() {
    return (
        <Section
            id="simulation"
            eyebrow="Démo en direct"
            title="Le comptage libre à la fermeture, en pratique"
            lead="Faites le test avec un soir d’exemple : c’est exactement l’écran que voit votre caissier avant de fermer."
        >
            <Reveal>
                <ClosingSimulator />
            </Reveal>
        </Section>
    );
}

function MultiSite() {
    return (
        <Section muted eyebrow="Plusieurs bars" title={multiSite.title} lead={multiSite.text}>
            <div className="grid gap-8 lg:grid-cols-2 lg:items-center">
                <Reveal>
                    <ul className="flex flex-col gap-3.5">
                        {multiSite.points.map((point) => (
                            <li key={point} className="flex items-start gap-3 text-sm font-medium text-ink">
                                <span className="mt-0.5 flex size-5 shrink-0 items-center justify-center rounded-full bg-primary-soft text-primary">
                                    <Icon icon={Check} className="size-3.5" />
                                </span>
                                {point}
                            </li>
                        ))}
                    </ul>
                </Reveal>
                <Reveal delayMs={80}>
                    <Card className="card-lift flex items-center gap-4 p-6">
                        <span className="flex size-12 shrink-0 items-center justify-center rounded-control bg-accent-soft text-accent-ink">
                            <Icon icon={Smartphone} className="size-6" />
                        </span>
                        <p className="text-sm leading-relaxed text-ink-muted">
                            Aucune application lourde à installer : ouvrez {product.name} dans le navigateur de votre
                            téléphone et gardez un œil sur vos bars depuis chez vous ou en déplacement.
                        </p>
                    </Card>
                </Reveal>
            </div>
        </Section>
    );
}

function Offline() {
    return (
        <Section eyebrow="Coupure réseau" title={offline.title} lead={offline.text}>
            <ol className="grid gap-4 md:grid-cols-3">
                {offline.steps.map((step, index) => (
                    <li key={step.title}>
                        <Reveal delayMs={index * 60} className="h-full">
                            <Card className="card-lift flex h-full flex-col gap-3 p-5">
                                <div className="flex items-center gap-3">
                                    <span className="flex size-8 items-center justify-center rounded-full bg-primary text-sm font-semibold text-primary-ink tabular-nums">
                                        {index + 1}
                                    </span>
                                    <Icon icon={step.icon} className="size-5 text-accent-ink" />
                                </div>
                                <h3 className="text-base font-semibold text-ink">{step.title}</h3>
                                <p className="text-sm leading-relaxed text-ink-muted">{step.text}</p>
                            </Card>
                        </Reveal>
                    </li>
                ))}
            </ol>
        </Section>
    );
}

function Pricing() {
    return (
        <Section
            id="tarifs"
            muted
            eyebrow="Tarifs"
            title="Un forfait simple selon le nombre de bars"
            lead={`${billing.trial} ${billing.methods}`}
        >
            <div className="grid gap-5 lg:grid-cols-3">
                {plans.map((plan, index) => (
                    <Reveal key={plan.name} delayMs={index * 60} className="h-full">
                        <Card
                            className={cx(
                                'card-lift flex h-full flex-col gap-6 p-6',
                                plan.highlighted && 'border-primary ring-1 ring-primary',
                            )}
                        >
                            <div className="flex flex-col gap-1">
                                <div className="flex items-center justify-between gap-2">
                                    <h3 className="text-lg font-bold text-ink">{plan.name}</h3>
                                    {plan.highlighted && (
                                        <span className="rounded-full bg-accent-soft px-2.5 py-0.5 text-xs font-semibold text-accent-ink">
                                            Le plus choisi
                                        </span>
                                    )}
                                </div>
                                <p className="text-sm text-ink-muted">{plan.audience}</p>
                            </div>
                            <div className="flex flex-col gap-1">
                                <p>
                                    <span className="font-display text-3xl font-bold tracking-tight text-ink tabular-nums">
                                        {formatXaf(plan.priceMonthlyXaf)}
                                    </span>
                                    <span className="text-sm text-ink-subtle"> / mois</span>
                                </p>
                                <p className="text-sm text-ink-subtle">
                                    ou <span className="tabular-nums">{formatXaf(plan.priceYearlyXaf)}</span> / an
                                </p>
                            </div>
                            <ul className="flex flex-1 flex-col gap-2.5">
                                {plan.features.map((feature) => (
                                    <li key={feature} className="flex items-start gap-2.5 text-sm text-ink">
                                        <Icon icon={Check} className="mt-0.5 size-4 shrink-0 text-primary" />
                                        {feature}
                                    </li>
                                ))}
                            </ul>
                            <a
                                href={demoHref}
                                target="_blank"
                                rel="noopener noreferrer"
                                className={buttonClasses(plan.highlighted ? 'primary' : 'secondary', 'md', 'w-full')}
                            >
                                Choisir {plan.name}
                            </a>
                        </Card>
                    </Reveal>
                ))}
            </div>
        </Section>
    );
}

function Faq() {
    return (
        <Section eyebrow="Questions fréquentes" title="Vos questions, nos réponses">
            <Reveal>
                <div className="flex max-w-3xl flex-col divide-y divide-line rounded-card border border-line bg-surface shadow-[var(--shadow-card)]">
                    {faq.map((item) => (
                        <details key={item.question} className="group px-5 py-4">
                            <summary className="flex cursor-pointer list-none items-center justify-between gap-4 text-base font-medium text-ink">
                                {item.question}
                                <Icon
                                    icon={ChevronDown}
                                    className="size-4 shrink-0 text-ink-subtle transition-transform duration-200 group-open:rotate-180"
                                />
                            </summary>
                            <p className="mt-3 text-sm leading-relaxed text-ink-muted">{item.answer}</p>
                        </details>
                    ))}
                </div>
            </Reveal>
        </Section>
    );
}

function Footer() {
    const year = new Date().getFullYear();

    return (
        <footer id="contact" className="scroll-mt-16 bg-surface">
            <div className="mx-auto grid max-w-6xl gap-10 px-4 py-14 sm:px-6 md:grid-cols-3">
                <div className="flex flex-col gap-3">
                    <div className="flex items-center gap-2.5">
                        <BrandMark />
                        <span className="font-display text-base font-bold text-ink">{product.name}</span>
                    </div>
                    <p className="text-sm text-ink-muted">
                        {product.tagline}, par {product.publisher}.
                    </p>
                    <DemoButton className="self-start" />
                </div>
                <div className="flex flex-col gap-3">
                    <h2 className="text-sm font-semibold text-ink">Contact</h2>
                    <ul className="flex flex-col gap-2.5 text-sm text-ink-muted">
                        <li>
                            <a
                                href={`tel:${contact.phone.replaceAll(' ', '')}`}
                                className="flex items-center gap-2 hover:text-primary"
                            >
                                <Icon icon={Phone} />
                                <span className="tabular-nums">{contact.phone}</span>
                            </a>
                        </li>
                        <li>
                            <a
                                href={demoHref}
                                target="_blank"
                                rel="noopener noreferrer"
                                className="flex items-center gap-2 hover:text-primary"
                            >
                                <Icon icon={MessageCircle} />
                                WhatsApp
                            </a>
                        </li>
                        <li>
                            <a href={`mailto:${contact.email}`} className="flex items-center gap-2 hover:text-primary">
                                <Icon icon={Mail} />
                                {contact.email}
                            </a>
                        </li>
                        <li>{contact.city}</li>
                    </ul>
                </div>
                <div id="mentions-legales" className="flex flex-col gap-3">
                    <h2 className="text-sm font-semibold text-ink">Mentions légales</h2>
                    <div className="flex flex-col gap-1.5 text-sm text-ink-muted">
                        <p>{legal.publisher}</p>
                        <p>{legal.registration}</p>
                        <p>{legal.hosting}</p>
                    </div>
                </div>
            </div>
            <div className="border-t border-line">
                <p className="mx-auto max-w-6xl px-4 py-5 text-xs text-ink-subtle sm:px-6">
                    © <span className="tabular-nums">{year}</span> {product.publisher}. Tous droits réservés.
                </p>
            </div>
        </footer>
    );
}
