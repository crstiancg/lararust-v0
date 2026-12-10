import { isPublished, type Post } from '../types/post';

export default function PublishedBadge({ post }: { post: Post }) {
    const published = isPublished(post);
    const scheduled = !published && post.published_at !== null;

    const label = published ? 'published' : scheduled ? 'scheduled' : 'draft';
    const style = published
        ? 'bg-green-100 text-green-800'
        : scheduled
          ? 'bg-blue-100 text-blue-800'
          : 'bg-gray-100 text-gray-700';

    return <span className={`inline-block rounded-full px-2 py-0.5 text-xs font-medium ${style}`}>{label}</span>;
}
