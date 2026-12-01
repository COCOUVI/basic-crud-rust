use laravel::cookie::Cookie;
use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidationError};

#[derive(Clone, Copy, Default)]
pub enum Locale {
    #[default]
    En,
    Fr,
    Ar,
    Hi,
    Gu,
}

impl Locale {
    fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "en" => Self::En,
            "fr" => Self::Fr,
            "ar" => Self::Ar,
            "hi" => Self::Hi,
            "gu" => Self::Gu,
            _ => return None,
        })
    }

    pub fn web(request: &Request) -> Self {
        request
            .cookie("crud_locale")
            .as_deref()
            .and_then(Self::parse)
            .unwrap_or_default()
    }

    pub fn api(request: &Request) -> Self {
        request
            .header("accept-language")
            .unwrap_or_default()
            .split(',')
            .filter_map(|entry| {
                let (lang, quality) = entry.trim().split_once(';').unwrap_or((entry.trim(), "q=1"));
                let quality = quality.trim().strip_prefix("q=")?.parse::<f32>().ok()?;
                let lang = lang.split('-').next()?.to_ascii_lowercase();
                (quality > 0.0 && quality <= 1.0)
                    .then(|| Self::parse(&lang).map(|locale| (quality, locale)))
                    .flatten()
            })
            .fold(
                (0.0, Self::En),
                |best, candidate| if candidate.0 > best.0 { candidate } else { best },
            )
            .1
    }

    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
            Self::Ar => "ar",
            Self::Hi => "hi",
            Self::Gu => "gu",
        }
    }

    pub const fn direction(self) -> &'static str {
        if matches!(self, Self::Ar) { "rtl" } else { "ltr" }
    }

    pub fn validation(self, error: ValidationError) -> ValidationError {
        let ValidationError::Invalid(errors) = error else {
            return error;
        };
        if matches!(self, Self::En) {
            return ValidationError::Invalid(errors);
        }
        let mut translated = InvalidInput::new();
        for (field, messages) in errors.errors() {
            let key = if messages.iter().any(|message| message.contains("required")) {
                "required"
            } else {
                match field.as_str() {
                    "title" => "title_invalid",
                    "slug" => "slug_length",
                    "category_id" => "category_invalid",
                    "tags" => "tag_count",
                    _ => "invalid",
                }
            };
            translated.add(field, self.message(key));
        }
        ValidationError::Invalid(translated)
    }

    pub fn message(self, key: &str) -> &'static str {
        let messages = match key {
            "created" => [
                "Post created successfully.",
                "Article créé.",
                "تم إنشاء المنشور بنجاح.",
                "पोस्ट बन गई।",
                "પોસ્ટ બનાવવામાં આવી.",
            ],
            "updated" => [
                "Post updated successfully.",
                "Article mis à jour.",
                "تم تحديث المنشور بنجاح.",
                "पोस्ट अपडेट हो गई।",
                "પોસ્ટ અપડેટ થઈ.",
            ],
            "deleted" => [
                "Post deleted successfully.",
                "Article supprimé.",
                "تم حذف المنشور بنجاح.",
                "पोस्ट हटा दी गई।",
                "પોસ્ટ કાઢી નાખવામાં આવી.",
            ],
            "featured" => [
                "Featured status updated.",
                "Statut de mise en avant modifié.",
                "تم تحديث حالة التمييز.",
                "फ़ीचर स्थिति अपडेट हो गई।",
                "વિશેષ સ્થિતિ અપડેટ થઈ.",
            ],
            "required" => [
                "This field is required.",
                "Ce champ est obligatoire.",
                "هذا الحقل مطلوب.",
                "यह फ़ील्ड आवश्यक है।",
                "આ ફીલ્ડ આવશ્યક છે.",
            ],
            "invalid" => [
                "This value is invalid.",
                "Cette valeur est invalide.",
                "هذه القيمة غير صالحة.",
                "यह मान अमान्य है।",
                "આ મૂલ્ય અમાન્ય છે.",
            ],
            "title_invalid" => [
                "Enter text of up to 100 characters.",
                "Saisissez un titre de 100 caractères maximum.",
                "أدخل عنوانًا لا يتجاوز 100 حرف.",
                "अधिकतम 100 वर्णों का शीर्षक लिखें।",
                "100 અક્ષર સુધીનું શીર્ષક દાખલ કરો.",
            ],
            "slug_length" => [
                "The slug may have up to 120 characters.",
                "L’identifiant peut contenir jusqu’à 120 caractères.",
                "يمكن أن يحتوي المعرّف على 120 حرفًا.",
                "स्लग में अधिकतम 120 वर्ण हो सकते हैं।",
                "સ્લગમાં 120 અક્ષર સુધી હોઈ શકે છે.",
            ],
            "slug_format" => [
                "Use ASCII letters, numbers, dashes or underscores.",
                "Utilisez des lettres ASCII, chiffres, tirets ou tirets bas.",
                "استخدم أحرف ASCII أو أرقامًا أو شرطات أو شرطات سفلية.",
                "ASCII अक्षर, अंक, डैश या अंडरस्कोर इस्तेमाल करें।",
                "ASCII અક્ષરો, અંકો, ડૅશ અથવા અન્ડરસ્કોર વાપરો.",
            ],
            "slug_unique" => [
                "The slug has already been taken.",
                "Cet identifiant est déjà utilisé.",
                "هذا المعرّف مستخدم بالفعل.",
                "यह स्लग पहले से इस्तेमाल में है।",
                "આ સ્લગ પહેલેથી વપરાય છે.",
            ],
            "category_invalid" => [
                "Choose a valid category.",
                "Choisissez une catégorie valide.",
                "اختر فئة صالحة.",
                "कोई मान्य श्रेणी चुनें।",
                "માન્ય શ્રેણી પસંદ કરો.",
            ],
            "tag_count" => [
                "Use at most three tags.",
                "Utilisez au maximum trois étiquettes.",
                "استخدم ثلاث وسوم على الأكثر.",
                "अधिकतम तीन टैग इस्तेमाल करें।",
                "વધુમાં વધુ ત્રણ ટૅગ વાપરો.",
            ],
            "tag_length" => [
                "Each tag may have up to 20 characters.",
                "Chaque étiquette peut contenir jusqu’à 20 caractères.",
                "يمكن أن يحتوي كل وسم على 20 حرفًا.",
                "हर टैग में अधिकतम 20 वर्ण हो सकते हैं।",
                "દરેક ટૅગમાં 20 અક્ષર સુધી હોઈ શકે છે.",
            ],
            "date_invalid" => [
                "Enter a valid publication date.",
                "Saisissez une date de publication valide.",
                "أدخل تاريخ نشر صالحًا.",
                "प्रकाशन की मान्य तारीख दर्ज करें।",
                "પ્રકાશનની માન્ય તારીખ દાખલ કરો.",
            ],
            "image_required" => [
                "An image is required.",
                "Une image est obligatoire.",
                "الصورة مطلوبة.",
                "एक छवि आवश्यक है।",
                "છબી આવશ્યક છે.",
            ],
            "image_invalid" => [
                "Upload a valid image.",
                "Ajoutez une image valide.",
                "حمّل صورة صالحة.",
                "एक मान्य छवि अपलोड करें।",
                "માન્ય છબી અપલોડ કરો.",
            ],
            "image_too_large" => [
                "The image exceeds the size limit.",
                "L’image dépasse la taille autorisée.",
                "الصورة تتجاوز الحجم المسموح به.",
                "छवि आकार सीमा से बड़ी है।",
                "છબી કદ મર્યાદા કરતાં મોટી છે.",
            ],
            "image_download_failed" => [
                "The image could not be downloaded.",
                "Impossible de télécharger l’image.",
                "تعذّر تنزيل الصورة.",
                "छवि डाउनलोड नहीं हो सकी।",
                "છબી ડાઉનલોડ થઈ શકી નહીં.",
            ],
            _ => return "",
        };
        messages[match self {
            Self::En => 0,
            Self::Fr => 1,
            Self::Ar => 2,
            Self::Hi => 3,
            Self::Gu => 4,
        }]
    }
}

#[laravel::query]
pub struct LocaleQuery {
    return_to: Option<String>,
}

pub async fn switch(Params(code): Params<String>, Query(query): Query<LocaleQuery>) -> laravel::Result<Redirect> {
    let locale = Locale::parse(&code).or_abort(404)?;
    let target = query
        .return_to
        .as_deref()
        .filter(|value| safe_path(value))
        .unwrap_or("/posts");
    Ok(Redirect::to(target)
        .with_header("Cache-Control", "no-store")
        .with_cookie(Cookie::new("crud_locale", locale.code()).forever()))
}

fn safe_path(value: &str) -> bool {
    let path = value.split('?').next().unwrap_or_default();
    (path == "/posts"
        || path == "/posts/create"
        || path.strip_prefix("/posts/").is_some_and(|tail| {
            let id = tail.strip_suffix("/edit").unwrap_or(tail);
            !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit())
        }))
        && !value.bytes().any(|byte| byte.is_ascii_control() || byte == b'\\')
}
