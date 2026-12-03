use laravel::model::{model, create, update};
use spatie_sluggable::{SlugOptions, slug_hooks};

#[model(hooks, table = "example_posts")]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub slug: Option<String>,
}

impl Post {
    fn slug_options() -> SlugOptions<Self, Option<String>> {
        SlugOptions::create(Self::slug, |post, slug| post.slug = slug)
            .generate_slugs_from(Self::title)
    }
}

slug_hooks!(Post, Post::slug_options());
