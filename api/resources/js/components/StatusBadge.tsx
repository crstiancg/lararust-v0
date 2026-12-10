import type { ProductStatus } from '../types/product';

const styles: Record<ProductStatus, string> = {
    draft: 'bg-gray-100 text-gray-700',
    active: 'bg-green-100 text-green-800',
    archived: 'bg-amber-100 text-amber-800',
};

export default function StatusBadge({ status }: { status: ProductStatus }) {
    return (
        <span className={`inline-block rounded-full px-2 py-0.5 text-xs font-medium ${styles[status]}`}>{status}</span>
    );
}
