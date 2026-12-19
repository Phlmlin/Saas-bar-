import {
    Armchair,
    Banknote,
    BookOpen,
    Building2,
    ChefHat,
    ChartColumn,
    CreditCard,
    LayoutDashboard,
    NotebookPen,
    ShieldAlert,
    Landmark,
    Store,
    Users,
    Warehouse,
} from 'lucide-react';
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
                { label: 'Stocks', href: '/stock', icon: Warehouse },
                { label: 'Tables', href: '/tables', icon: Armchair },
                { label: 'Caisses', href: '/shifts', icon: Banknote },
                { label: 'Ardoises', href: '/customer-tabs', icon: NotebookPen },
                { label: 'Bilans', href: '/reports', icon: ChartColumn },
                { label: 'Journal', href: '/audit-logs', icon: ShieldAlert },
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
                { label: 'Stocks', href: '/stock', icon: Warehouse },
                { label: 'Tables', href: '/tables', icon: Armchair },
                { label: 'Caisses', href: '/shifts', icon: Banknote },
                { label: 'Ardoises', href: '/customer-tabs', icon: NotebookPen },
                { label: 'Bilans', href: '/reports', icon: ChartColumn },
                { label: 'Journal', href: '/audit-logs', icon: ShieldAlert },
                { label: 'Bar et cuisine', href: '/preparation', icon: ChefHat },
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
    // The catalog and the stock of a site live under its establishment's URL.
    const inCatalog = /^\/establishments\/\d+\/products(\/|$)|^\/products\//.test(path);
    const inStock = /^\/establishments\/\d+\/(stock-movements|purchases|losses|inventories)(\/|$)/.test(path);
    if (href === '/catalog') {
        return inCatalog || path === href;
    }
    if (href === '/stock') {
        return inStock || path === href;
    }
    const inTables = /^\/establishments\/\d+\/tables(\/|$)/.test(path);
    if (href === '/tables') {
        return inTables || path === href;
    }
    const inShifts = /^\/establishments\/\d+\/shifts(\/|$)/.test(path);
    if (href === '/shifts') {
        return inShifts || path === href || path.startsWith('/shifts/');
    }
    const inTabs = /^\/establishments\/\d+\/customer-tabs(\/|$)/.test(path);
    if (href === '/customer-tabs') {
        return inTabs || path === href || path.startsWith('/customer-tabs/');
    }
    return (
        !inCatalog && !inStock && !inTables && !inShifts && !inTabs && (path === href || path.startsWith(`${href}/`))
    );
}
