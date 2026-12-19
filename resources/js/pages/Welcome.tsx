import { Head } from '@inertiajs/react';
import { ArrowRight, Check, ChevronDown, LogIn, Mail, Menu, MessageCircle, Phone, Smartphone, X } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';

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
import { formatXaf } from '@/lib/format';

const navigation = [
    { href: '#fonctionnalites', label: 'Fonctionnalités' },
    { href: '#tarifs', label: 'Tarifs' },
    { href: '#contact', label: 'Contact' },
];

export default function Welcome() {
    return (
        <div data-theme="pilotage" className="min-h-screen bg-canvas text-ink">
            <Head title={`${product.name}, ${product.tagline.toLowerCase()}`} />
            <Header />
            <main>
                <Hero />
                <Problems />
                <Features />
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
        <header className="sticky top-0 z-10 border-b border-line bg-surface/95 backdrop-blur">
            <div className="mx-auto flex h-16 max-w-6xl items-center justify-between gap-4 px-4 sm:px-6">
                <a href="#" className="flex items-center gap-2.5">
                    <BrandMark />
                    <span className="text-base font-semibold tracking-tight">{product.name}</span>
                </a>
                <nav aria-label="Navigation principale" className="hidden items-center gap-8 md:flex">
                    {navigation.map((item) => (
                        <a key={item.href} href={item.href} className="text-sm text-ink-muted hover:text-ink">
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
                <nav aria-label="Navigation mobile" className="border-t border-line px-4 py-3 md:hidden">
                    <ul className="flex flex-col">
                        {navigation.map((item) => (
                            <li key={item.href}>
                                <a
                                    href={item.href}
                                    onClick={() => setOpen(false)}
                                    className="block rounded-control px-2 py-3 text-sm text-ink-muted hover:bg-surface-muted hover:text-ink"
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
        <section className="border-b border-line bg-surface">
            <div className="mx-auto grid max-w-6xl items-center gap-12 px-4 py-16 sm:px-6 lg:grid-cols-2 lg:py-24">
                <div className="flex flex-col gap-6">
                    <p className="text-sm font-medium text-primary">{product.tagline}</p>
                    <h1 className="text-3xl font-semibold tracking-tight text-balance sm:text-4xl lg:text-5xl">
                        {hero.title}
                    </h1>
                    <p className="max-w-xl text-base text-ink-muted sm:text-lg">{hero.lead}</p>
                    <div className="flex flex-col gap-3 sm:flex-row">
                        <DemoButton />
                        <a href="#fonctionnalites" className={buttonClasses('secondary')}>
                            Voir les fonctionnalités
                        </a>
                    </div>
                </div>
                <DashboardPreview />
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
                <div className="flex max-w-2xl flex-col gap-3">
                    {eyebrow && <p className="text-sm font-medium text-primary">{eyebrow}</p>}
                    <h2 className="text-2xl font-semibold tracking-tight text-balance sm:text-3xl">{title}</h2>
                    {lead && <p className="text-base text-ink-muted">{lead}</p>}
                </div>
                {children}
            </div>
        </section>
    );
}

function PointCard({ point }: { point: Point }) {
    return (
        <Card className="flex flex-col gap-3 p-5">
            <span className="flex size-10 items-center justify-center rounded-control bg-primary-soft text-primary">
                <Icon icon={point.icon} className="size-5" />
            </span>
            <h3 className="text-base font-semibold">{point.title}</h3>
            <p className="text-sm text-ink-muted">{point.text}</p>
        </Card>
    );
}

function Problems() {
    return (
        <Section
            muted
            eyebrow="Le problème"
            title="Ce que vit un gérant chaque soir"
            lead="Sans outil adapté, l’argent se perd entre le comptoir, la caisse et la réserve."
        >
            <div className="grid gap-4 md:grid-cols-3">
                {problems.map((point) => (
                    <PointCard key={point.title} point={point} />
                ))}
            </div>
        </Section>
    );
}

function Features() {
    return (
        <Section
            id="fonctionnalites"
            eyebrow="Fonctionnalités"
            title={`Tout ce qu’il faut pour tenir un bar, dans ${product.name}`}
            lead="De la prise de commande au bilan du mois, chaque étape est tracée et contrôlée."
        >
            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                {features.map((point) => (
                    <PointCard key={point.title} point={point} />
                ))}
            </div>
        </Section>
    );
}

function MultiSite() {
    return (
        <Section muted eyebrow="Plusieurs établissements" title={multiSite.title} lead={multiSite.text}>
            <div className="grid gap-8 lg:grid-cols-2 lg:items-center">
                <ul className="flex flex-col gap-3">
                    {multiSite.points.map((point) => (
                        <li key={point} className="flex items-start gap-3 text-sm">
                            <Icon icon={Check} className="mt-0.5 size-4 text-success" />
                            {point}
                        </li>
                    ))}
                </ul>
                <Card className="flex items-center gap-4 p-5">
                    <span className="flex size-12 shrink-0 items-center justify-center rounded-control bg-primary-soft text-primary">
                        <Icon icon={Smartphone} className="size-6" />
                    </span>
                    <p className="text-sm text-ink-muted">
                        Aucune application à installer : ouvrez {product.name} dans le navigateur de votre téléphone, et
                        suivez vos sites depuis la maison ou en déplacement.
                    </p>
                </Card>
            </div>
        </Section>
    );
}

function Offline() {
    return (
        <Section eyebrow="Mode hors ligne" title={offline.title} lead={offline.text}>
            <ol className="grid gap-4 md:grid-cols-3">
                {offline.steps.map((step, index) => (
                    <li key={step.title}>
                        <Card className="flex h-full flex-col gap-3 p-5">
                            <div className="flex items-center gap-3">
                                <span className="flex size-8 items-center justify-center rounded-full bg-surface-muted text-sm font-semibold tabular-nums">
                                    {index + 1}
                                </span>
                                <Icon icon={step.icon} className="size-5 text-ink-subtle" />
                            </div>
                            <h3 className="text-base font-semibold">{step.title}</h3>
                            <p className="text-sm text-ink-muted">{step.text}</p>
                        </Card>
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
            title="Un forfait selon le nombre d’établissements"
            lead={`${billing.trial} ${billing.methods}`}
        >
            <div className="grid gap-4 lg:grid-cols-3">
                {plans.map((plan) => (
                    <Card
                        key={plan.name}
                        className={cx(
                            'flex flex-col gap-6 p-6',
                            plan.highlighted && 'border-primary ring-1 ring-primary',
                        )}
                    >
                        <div className="flex flex-col gap-1">
                            <div className="flex items-center justify-between gap-2">
                                <h3 className="text-lg font-semibold">{plan.name}</h3>
                                {plan.highlighted && (
                                    <span className="rounded-full bg-primary-soft px-2 py-0.5 text-xs font-medium text-primary">
                                        Le plus choisi
                                    </span>
                                )}
                            </div>
                            <p className="text-sm text-ink-muted">{plan.audience}</p>
                        </div>
                        <div className="flex flex-col gap-1">
                            <p>
                                <span className="text-3xl font-semibold tracking-tight tabular-nums">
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
                                <li key={feature} className="flex items-start gap-2.5 text-sm">
                                    <Icon icon={Check} className="mt-0.5 size-4 text-success" />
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
                ))}
            </div>
        </Section>
    );
}

function Faq() {
    return (
        <Section eyebrow="Questions fréquentes" title="Vos questions, nos réponses">
            <div className="flex max-w-3xl flex-col divide-y divide-line rounded-card border border-line">
                {faq.map((item) => (
                    <details key={item.question} className="group px-5 py-4">
                        <summary className="flex cursor-pointer list-none items-center justify-between gap-4 text-base font-medium">
                            {item.question}
                            <Icon
                                icon={ChevronDown}
                                className="size-4 text-ink-subtle transition-transform group-open:rotate-180"
                            />
                        </summary>
                        <p className="mt-3 text-sm text-ink-muted">{item.answer}</p>
                    </details>
                ))}
            </div>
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
                        <span className="text-base font-semibold">{product.name}</span>
                    </div>
                    <p className="text-sm text-ink-muted">
                        {product.tagline}, par {product.publisher}.
                    </p>
                    <DemoButton className="self-start" />
                </div>
                <div className="flex flex-col gap-3">
                    <h2 className="text-sm font-semibold">Contact</h2>
                    <ul className="flex flex-col gap-2.5 text-sm text-ink-muted">
                        <li>
                            <a
                                href={`tel:${contact.phone.replaceAll(' ', '')}`}
                                className="flex items-center gap-2 hover:text-ink"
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
                                className="flex items-center gap-2 hover:text-ink"
                            >
                                <Icon icon={MessageCircle} />
                                WhatsApp
                            </a>
                        </li>
                        <li>
                            <a href={`mailto:${contact.email}`} className="flex items-center gap-2 hover:text-ink">
                                <Icon icon={Mail} />
                                {contact.email}
                            </a>
                        </li>
                        <li>{contact.city}</li>
                    </ul>
                </div>
                <div id="mentions-legales" className="flex flex-col gap-3">
                    <h2 className="text-sm font-semibold">Mentions légales</h2>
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
