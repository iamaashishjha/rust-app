ALTER TABLE posts
    ADD COLUMN kind text NOT NULL DEFAULT 'article' CHECK (kind IN ('article','update')),
    ADD COLUMN visibility text NOT NULL DEFAULT 'public' CHECK (visibility IN ('public','members','followers','only_me')),
    ADD CONSTRAINT editorial_posts_are_public CHECK (kind <> 'article' OR visibility = 'public');
CREATE INDEX community_feed ON posts (id DESC) WHERE kind='update' AND status='published';
CREATE INDEX community_profile_feed ON posts (author_id,id DESC) WHERE kind='update' AND status='published';
CREATE TABLE follows (
    follower_id bigint REFERENCES users(id) ON DELETE CASCADE,
    followed_id bigint REFERENCES users(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY(follower_id,followed_id),
    CHECK(follower_id<>followed_id)
);
CREATE INDEX follows_followed ON follows(followed_id,follower_id);
CREATE TABLE blocks (
    blocker_id bigint REFERENCES users(id) ON DELETE CASCADE,
    blocked_id bigint REFERENCES users(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY(blocker_id,blocked_id),
    CHECK(blocker_id<>blocked_id)
);
CREATE TABLE member_reports (
    reporter_id bigint REFERENCES users(id) ON DELETE CASCADE,
    subject_id bigint REFERENCES users(id) ON DELETE CASCADE,
    reason text NOT NULL,
    status text NOT NULL DEFAULT 'open' CHECK (status IN ('open','resolved','dismissed')),
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY(reporter_id,subject_id),
    CHECK(reporter_id<>subject_id)
);
CREATE INDEX member_reports_status ON member_reports(status,created_at DESC);
CREATE TABLE profile_images (
    user_id bigint REFERENCES users(id) ON DELETE CASCADE,
    slot text CHECK (slot IN ('avatar','cover')),
    content_type text NOT NULL CHECK (content_type IN ('image/jpeg','image/png','image/webp','image/gif')),
    image bytea NOT NULL,
    PRIMARY KEY(user_id,slot)
);
CREATE FUNCTION members_can_connect(viewer bigint, subject bigint)
RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT NOT EXISTS (SELECT 1 FROM blocks WHERE blocker_id=viewer AND blocked_id=subject)
       AND NOT EXISTS (SELECT 1 FROM blocks WHERE blocker_id=subject AND blocked_id=viewer)
$$;
CREATE FUNCTION post_is_visible(viewer bigint, author bigint, audience text)
RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT members_can_connect(viewer,author) AND (
        audience='public' OR coalesce(viewer=author,false) OR
        (viewer IS NOT NULL AND (audience='members' OR (audience='followers' AND
            EXISTS (SELECT 1 FROM follows WHERE follower_id=viewer AND followed_id=author))))
    )
$$;
