-- Create pictures table
CREATE TABLE IF NOT EXISTS pictures (
    id SERIAL PRIMARY KEY,
    url TEXT NOT NULL,
    caption TEXT
);

-- Insert some sample pictures (using Unsplash as placeholder)
INSERT INTO pictures (url, caption) VALUES
    ('https://images.unsplash.com/photo-1506905925346-21bda4d32df4?w=800', 'Beautiful Mountain Landscape'),
    ('https://images.unsplash.com/photo-1469474968028-56623f02e42e?w=800', 'Serene Nature Scene'),
    ('https://images.unsplash.com/photo-1441974231531-c6227db76b6e?w=800', 'Forest Path'),
    ('https://images.unsplash.com/photo-1472214103451-9374bd1c798e?w=800', 'Cloudy Sky'),
    ('https://images.unsplash.com/photo-1501785888041-af3ef285b470?w=800', 'Peaceful Sunset');
