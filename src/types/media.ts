export interface MediaItem {
  id?: number;
  title: string;
  file_path: string;
  media_type: "video" | "image" | "audio";
  file_size: number;
  duration: number;
  resolution?: string;
  codec?: string;
  bitrate: number;
  description?: string;
  rating: number;
  year?: number;
  season?: number;
  episode?: number;
  artist_id?: number;
  tag_ids?: string;
  cover_path?: string;
  thumbnail_path?: string;
  hash?: string;
  created_at?: string;
  updated_at?: string;
}

export interface Artist {
  id?: number;
  name: string;
  avatar?: string;
  bio?: string;
  created_at?: string;
}

export interface Gallery {
  id?: number;
  title: string;
  description?: string;
  cover_path?: string;
  created_at?: string;
}

export interface Tag {
  id?: number;
  name: string;
  color?: string;
  parent_id?: number;
  created_at?: string;
}

export interface Article {
  id?: number;
  title: string;
  content?: string;
  author?: string;
  cover_path?: string;
  tags?: string;
  word_count: number;
  created_at?: string;
  updated_at?: string;
}

export interface Novel {
  id?: number;
  title: string;
  author?: string;
  cover_path?: string;
  description?: string;
  tags?: string;
  total_chapters: number;
  created_at?: string;
  updated_at?: string;
}

export interface Chapter {
  id?: number;
  novel_id: number;
  title: string;
  content?: string;
  sort_order: number;
  created_at?: string;
}

export interface User {
  id?: number;
  username: string;
  display_name?: string;
  avatar?: string;
  is_admin: boolean;
  created_at?: string;
  last_login?: string;
}

export interface LoginRequest {
  username: string;
  password: string;
}

export interface LoginResponse {
  token: string;
  user: User;
}

export interface ScanResult {
  scanned: number;
  imported: number;
  skipped: number;
  errors: string[];
}

export interface MediaStats {
  total: number;
  by_type: Record<string, number>;
  total_size: number;
}

export interface TranscodeRequest {
  media_id: number;
  output_format: string;
  resolution?: string;
  codec?: string;
  bitrate?: number;
}

export interface TranscodeResult {
  success: boolean;
  output_path?: string;
  message: string;
}

export interface DedupResult {
  duplicates_found: number;
  duplicates: [number, number][];
}

export interface Favorite {
  id?: number;
  user_id: number;
  media_id: number;
  created_at?: string;
}

export interface HistoryItem {
  id?: number;
  user_id: number;
  media_id: number;
  action: string;
  created_at?: string;
}
