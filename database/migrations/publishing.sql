CREATE TABLE roles (
    name text PRIMARY KEY CHECK (name IN ('admin', 'author', 'audience'))
);
INSERT INTO roles VALUES ('admin'), ('author'), ('audience');
ALTER TABLE users
    ADD COLUMN username text,
    ADD COLUMN bio text NOT NULL DEFAULT '',
    ADD COLUMN avatar text,
    ADD COLUMN role text NOT NULL DEFAULT 'audience' REFERENCES roles(name),
    ADD COLUMN status text NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'suspended', 'banned'));
UPDATE users SET username = 'member-' || id;
ALTER TABLE users ALTER COLUMN username SET NOT NULL;
CREATE UNIQUE INDEX users_username_unique ON users (lower(username));
CREATE UNIQUE INDEX users_email_insensitive_unique ON users (lower(email));
CREATE INDEX users_role_status ON users (role, status);
CREATE TABLE categories (id bigserial PRIMARY KEY, name text NOT NULL UNIQUE, slug text NOT NULL UNIQUE);
CREATE TABLE tags (id bigserial PRIMARY KEY, name text NOT NULL UNIQUE, slug text NOT NULL UNIQUE);
CREATE TABLE posts (
    id bigserial PRIMARY KEY,
    author_id bigint NOT NULL REFERENCES users(id),
    category_id bigint REFERENCES categories(id) ON DELETE SET NULL,
    title text NOT NULL, slug text NOT NULL UNIQUE, excerpt text NOT NULL, content text NOT NULL,
    featured_image bytea,
    image_type text,
    seo_title text NOT NULL DEFAULT '',
    seo_description text NOT NULL DEFAULT '',
    reading_time integer NOT NULL DEFAULT 1 CHECK (reading_time > 0),
    status text NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','pending_review','approved','published','rejected','disabled','archived')),
    moderation_reason text, moderated_at timestamptz,
    scheduled_at timestamptz, published_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX posts_feed ON posts(status, published_at DESC, id DESC);
CREATE INDEX posts_author ON posts(author_id, id DESC);
CREATE INDEX posts_schedule ON posts(scheduled_at) WHERE status = 'approved' AND scheduled_at IS NOT NULL;
CREATE TABLE post_tags (
    post_id bigint REFERENCES posts(id) ON DELETE CASCADE,
    tag_id bigint REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (post_id, tag_id)
);
CREATE INDEX post_tags_tag ON post_tags(tag_id, post_id);
CREATE TABLE post_likes (
    post_id bigint REFERENCES posts(id) ON DELETE CASCADE,
    user_id bigint REFERENCES users(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(), PRIMARY KEY(post_id,user_id)
);
CREATE TABLE post_reactions (
    post_id bigint REFERENCES posts(id) ON DELETE CASCADE,
    user_id bigint REFERENCES users(id) ON DELETE CASCADE,
    reaction text NOT NULL CHECK (reaction IN ('like','love','haha','wow','sad','angry')),
    created_at timestamptz NOT NULL DEFAULT now(), PRIMARY KEY(post_id,user_id)
);
CREATE TABLE bookmarks (
    post_id bigint REFERENCES posts(id) ON DELETE CASCADE,
    user_id bigint REFERENCES users(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(), PRIMARY KEY(post_id,user_id)
);
CREATE INDEX bookmarks_user ON bookmarks(user_id, created_at DESC);
CREATE TABLE post_views (
    post_id bigint REFERENCES posts(id) ON DELETE CASCADE,
    user_id bigint REFERENCES users(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    last_read_at timestamptz NOT NULL DEFAULT now(), PRIMARY KEY(post_id,user_id)
);
CREATE INDEX post_views_user ON post_views(user_id,last_read_at DESC);
CREATE TABLE post_shares (
    post_id bigint REFERENCES posts(id) ON DELETE CASCADE,
    user_id bigint REFERENCES users(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(), PRIMARY KEY(post_id,user_id)
);
CREATE TABLE comments (
    id bigserial PRIMARY KEY,
    post_id bigint NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(id),
    parent_id bigint,
    content text NOT NULL,
    status text NOT NULL DEFAULT 'visible' CHECK (status IN ('visible','removed','deleted')),
    UNIQUE(id,post_id),
    FOREIGN KEY(parent_id,post_id) REFERENCES comments(id,post_id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(), updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX comments_post ON comments(post_id,id);
CREATE TABLE reports (
    id bigserial PRIMARY KEY,
    user_id bigint NOT NULL REFERENCES users(id),
    post_id bigint NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    comment_id bigint,
    reason text NOT NULL, status text NOT NULL DEFAULT 'open' CHECK (status IN ('open','resolved','dismissed')),
    FOREIGN KEY(comment_id,post_id) REFERENCES comments(id,post_id) ON DELETE CASCADE,
    UNIQUE NULLS NOT DISTINCT (user_id,post_id,comment_id),
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX reports_status ON reports(status,id DESC);
CREATE TABLE notifications (
    id bigserial PRIMARY KEY, user_id bigint NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    message text NOT NULL, read_at timestamptz, created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX notifications_user ON notifications(user_id,id DESC);
CREATE TABLE audit_logs (
    id bigserial PRIMARY KEY, admin_id bigint NOT NULL REFERENCES users(id),
    resource text NOT NULL, target_id bigint NOT NULL, action text NOT NULL, reason text NOT NULL,
    previous_state jsonb NOT NULL, new_state jsonb NOT NULL, created_at timestamptz NOT NULL DEFAULT now()
);
