import { BookOpen, Building2, CreditCard, LayoutDashboard, Landmark, Store, Users } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';

import type { AuthUser, Tenant } from '@/types';

export interface NavItem {
    label: string;
    href: string;
    icon: LucideIcon;
}

/**
 * The menu each role sees. It only hides what a role cannot use: the server checks every
 * route on its own.
 */
export function navigationFor(user: AuthUser, tenant: Tenant | null): NavItem[] {
    switch (user.role) {
        case 'super_admin':
            return [
                { label: "Vue d'ensemble", href: '/admin', icon: LayoutDashboard },
                { label: 'Organisations', href: '/admin/organizations', icon: Landmark },
            ];
        case 'owner':
            return [
                { label: 'Tableau de bord', href: '/dashboard', icon: LayoutDashboard },
                { label: 'Établissements', href: '/establishments', icon: Store },
                { label: 'Équipe', href: '/users', icon: Users },
                { label: 'Catalogue', href: '/catalog', icon: BookOpen },
                { label: 'Organisation', href: '/organization', icon: Building2 },
                { label: 'Abonnement', href: '/subscription', icon: CreditCard },
            ];
        case 'manager': {
            const site = tenant?.current_establishment_id;
            return [
                { label: 'Tableau de bord', href: '/dashboard', icon: LayoutDashboard },
                ...(site ? [{ label: 'Mon établissement', href: `/establishments/${site}`, icon: Store }] : []),
                { label: 'Équipe', href: '/users', icon: Users },
                { label: 'Catalogue', href: '/catalog', icon: BookOpen },
            ];
        }
        default:
            return [];
    }
}

export function isCurrent(currentUrl: string, href: string): boolean {
    const path = currentUrl.split('?')[0];
    if (href === '/admin') {
        return path === '/admin';
    }
    // The catalog of a site lives under its establishment's URL.
    const inCatalog = /^\/establishments\/\d+\/products(\/|$)|^\/products\//.test(path);
    if (href === '/catalog') {
        return inCatalog || path === href;
    }
    return !inCatalog && (path === href || path.startsWith(`${href}/`));
}
