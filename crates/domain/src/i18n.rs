//! Typed UI messages in Khmer (default) and English.
//!
//! Every key is declared once in the `messages!` table with **both**
//! translations on the same line, so a missing translation is a compile error.
//! Messages are whole sentences; values go in through named `{placeholders}`
//! with [`tf`], never by concatenating fragments.

use serde::{Deserialize, Serialize};
use time::{Date, Month, OffsetDateTime, UtcOffset};

use crate::eligibility::{CheckOutcome, Flag, PriorityBand, RuleId};
use crate::records::{
    EnrollmentStatus, IdPoorStatus, LookupState, Ministry, PovertyLevel, RecordKind,
    UnavailableReason,
};
use crate::status::{ApplicationStatus, DecisionOutcome, EventKind, Role};

/// UI language. Khmer is the default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lang {
    #[default]
    Km,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Km, Lang::En];

    /// BCP 47 tag for the `lang` attribute.
    pub const fn tag(self) -> &'static str {
        match self {
            Lang::Km => "km",
            Lang::En => "en",
        }
    }

    pub fn from_tag(tag: &str) -> Option<Self> {
        match tag.split(['-', '_']).next()?.to_ascii_lowercase().as_str() {
            "km" => Some(Lang::Km),
            "en" => Some(Lang::En),
            _ => None,
        }
    }
}

macro_rules! messages {
    ($($key:ident => $km:literal, $en:literal;)+) => {
        /// A UI message. Serializes as `snake_case` (used as `message_key` in API errors).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum MsgKey { $($key,)+ }

        impl MsgKey {
            /// Every key, for tests and tooling.
            pub const ALL: &'static [MsgKey] = &[$(MsgKey::$key,)+];

            /// The Khmer text.
            pub const fn km(self) -> &'static str {
                match self { $(MsgKey::$key => $km,)+ }
            }

            /// The English text.
            pub const fn en(self) -> &'static str {
                match self { $(MsgKey::$key => $en,)+ }
            }
        }
    };
}

messages! {
    // ---- App ----
    AppName => "ScholarLink", "ScholarLink";
    AppTagline => "ដាក់ពាក្យសុំអាហារូបករណ៍ម្តង ជាមួយកំណត់ត្រាដែលរដ្ឋបានផ្ទៀងផ្ទាត់", "Apply for a scholarship once, with records the government has already verified";
    LanguageKm => "ខ្មែរ", "ខ្មែរ";
    LanguageEn => "English", "English";
    SignInWithCamDigiKey => "ចូលដោយប្រើ CamDigiKey", "Sign in with CamDigiKey";
    StepOfTotal => "ជំហានទី {step} នៃ {total}", "Step {step} of {total}";
    DeclarationLowIncome => "គ្រួសារខ្ញុំមានចំណូលទាប", "My household has a low income";

    // ---- Application status ----
    StatusDraft => "សេចក្តីព្រាង", "Draft";
    StatusSubmitted => "បានដាក់ពាក្យ", "Submitted";
    StatusVerifying => "កំពុងផ្ទៀងផ្ទាត់", "Verifying";
    StatusUnderReview => "កំពុងពិនិត្យ", "Under review";
    StatusNeedsInfo => "ត្រូវការព័ត៌មានបន្ថែម", "More information needed";
    StatusApproved => "បានអនុម័ត", "Approved";
    StatusWaitlisted => "ក្នុងបញ្ជីរង់ចាំ", "Waitlisted";
    StatusRejected => "មិនបានអនុម័ត", "Not approved";
    StatusWithdrawn => "បានដកពាក្យ", "Withdrawn";

    // ---- Roles ----
    RoleStudent => "និស្សិត", "Student";
    RoleReviewer => "អ្នកពិនិត្យ", "Reviewer";
    RoleChair => "ប្រធានគណៈកម្មការ", "Committee chair";
    RoleOfficer => "មន្ត្រីជួយដាក់ពាក្យ", "Assisting officer";
    RoleSystem => "ប្រព័ន្ធ ScholarLink", "ScholarLink system";

    // ---- Records and their sources ----
    RecordIdPoor => "ស្ថានភាព IDPoor", "IDPoor status";
    RecordBacII => "លទ្ធផលប្រឡងបាក់ឌុប", "BacII exam result";
    RecordEnrollment => "ការចុះឈ្មោះចូលរៀនថ្នាក់ឧត្តមសិក្សា", "University enrollment";
    MinistryPlanning => "ក្រសួងផែនការ", "Ministry of Planning";
    MinistryEducation => "ក្រសួងអប់រំ យុវជន និងកីឡា", "Ministry of Education, Youth and Sport";
    MinistryHigherEducation => "គ្រឹះស្ថានឧត្តមសិក្សា តាមរយៈក្រសួងអប់រំ", "Higher-education institution, via MoEYS";

    // ---- Verified Record row ----
    LookupPending => "កំពុងស្នើសុំ…", "Requesting…";
    LookupVerified => "បានផ្ទៀងផ្ទាត់", "Verified";
    LookupNotFound => "រកមិនឃើញ", "Not found";
    LookupUnavailable => "សេវាមិនទាន់ឆ្លើយតប កំពុងព្យាយាមម្តងទៀត", "Service not responding, retrying";
    RecordFetchedAt => "ទាញយកម៉ោង {time}", "Fetched {time}";
    RecordXRoadId => "សារ X-Road {id}", "X-Road message {id}";
    RecordRetryIn => "នឹងព្យាយាមម្តងទៀតក្នុង {seconds} វិនាទី", "Retrying in {seconds} s";
    UnavailableTimeout => "សេវាឆ្លើយតបយឺតពេក", "The service took too long to answer";
    UnavailableServiceError => "សេវាមានបញ្ហាបណ្តោះអាសន្ន", "The service has a temporary problem";
    UnavailableCircuitOpen => "យើងផ្អាកការស្នើសុំទៅសេវានេះមួយរយៈខ្លី", "We paused requests to this service for a moment";
    UnavailableBadResponse => "សេវាបានឆ្លើយតបជាទម្រង់ដែលយើងមិនអាចអានបាន", "The service sent an answer we could not read";

    // ---- Record values ----
    PovertyLevel1 => "កម្រិត 1", "Level 1";
    PovertyLevel2 => "កម្រិត 2", "Level 2";
    PovertyLevelNotStated => "មិនបានបញ្ជាក់កម្រិត", "Level not stated";
    IdPoorEligible => "ស្ថិតក្នុង IDPoor", "In IDPoor";
    IdPoorPending => "កំពុងវាយតម្លៃ", "Assessment pending";
    IdPoorNotEligible => "មិនស្ថិតក្នុង IDPoor", "Not in IDPoor";
    IdPoorExpired => "ផុតសុពលភាព", "Expired";
    ValidUntil => "មានសុពលភាពដល់ {date}", "Valid until {date}";
    BacIIGradeValue => "និទ្ទេស {grade}", "Grade {grade}";
    ExamYearValue => "សម័យប្រឡង {year}", "Exam year {year}";
    EnrollmentActive => "កំពុងសិក្សា", "Active";
    EnrollmentDeferred => "ពន្យារការសិក្សា", "Deferred";
    EnrollmentWithdrawn => "បានឈប់សិក្សា", "Withdrawn";
    YearOfStudyValue => "ឆ្នាំទី {year}", "Year {year}";

    // ---- Eligibility checklist ----
    RuleIdPoor => "គ្រួសារមានចំណូលទាប (IDPoor)", "Low-income household (IDPoor)";
    RuleBacII => "និទ្ទេសបាក់ឌុបអប្បបរមា", "Minimum BacII grade";
    RuleEnrollment => "កំពុងចុះឈ្មោះសិក្សា", "Active enrollment";
    OutcomePass => "បំពេញលក្ខខណ្ឌ", "Meets";
    OutcomeFail => "មិនបំពេញលក្ខខណ្ឌ", "Does not meet";
    OutcomeMissing => "កំពុងរង់ចាំកំណត់ត្រា", "Waiting for record";
    OutcomeNeedsHuman => "ត្រូវឱ្យអ្នកពិនិត្យសម្រេច", "Reviewer to decide";
    ExplainIdPoorValidLevel1 => "គ្រួសារមានប័ណ្ណ IDPoor កម្រិត 1 ដែលនៅមានសុពលភាព។", "The household holds a valid IDPoor Level 1 card.";
    ExplainIdPoorValidLevel2 => "គ្រួសារមានប័ណ្ណ IDPoor កម្រិត 2 ដែលនៅមានសុពលភាព។", "The household holds a valid IDPoor Level 2 card.";
    ExplainIdPoorValid => "គ្រួសារមានប័ណ្ណ IDPoor ដែលនៅមានសុពលភាព។", "The household holds a valid IDPoor card.";
    ExplainIdPoorExpired => "ប័ណ្ណ IDPoor ផុតសុពលភាពហើយ។ គ្រួសារអាចស្នើសុំបន្តនៅសាលាឃុំ ឬសង្កាត់។", "The IDPoor card has expired. The household can renew it at the commune office.";
    ExplainIdPoorPending => "ការវាយតម្លៃ IDPoor របស់គ្រួសារកំពុងដំណើរការ។", "The household's IDPoor assessment is in progress.";
    ExplainIdPoorNotEligible => "គ្រួសារត្រូវបានវាយតម្លៃ ហើយមិនស្ថិតក្នុង IDPoor។", "The household was assessed and is not in IDPoor.";
    ExplainIdPoorNotFound => "រកមិនឃើញកំណត់ត្រា IDPoor។ អ្នកពិនិត្យនឹងពិចារណាភស្តុតាងផ្សេងទៀត។", "No IDPoor record was found. A reviewer will consider other evidence.";
    ExplainBacIIMeetsMinimum => "និទ្ទេសបាក់ឌុបបំពេញតាមលក្ខខណ្ឌអប្បបរមារបស់កម្មវិធី។", "The BacII grade meets the programme minimum.";
    ExplainBacIIBelowMinimum => "និទ្ទេសបាក់ឌុបទាបជាងលក្ខខណ្ឌអប្បបរមារបស់កម្មវិធី។", "The BacII grade is below the programme minimum.";
    ExplainBacIINotFound => "រកមិនឃើញលទ្ធផលបាក់ឌុបសម្រាប់និស្សិតនេះ។", "No BacII result was found for this student.";
    ExplainEnrollmentActive => "និស្សិតកំពុងចុះឈ្មោះសិក្សា។", "The student is enrolled and studying.";
    ExplainEnrollmentDeferred => "និស្សិតបានពន្យារការសិក្សា។", "The student has deferred their studies.";
    ExplainEnrollmentWithdrawn => "និស្សិតបានឈប់សិក្សា។", "The student has withdrawn from their studies.";
    ExplainEnrollmentNotFound => "រកមិនឃើញកំណត់ត្រាចុះឈ្មោះចូលរៀន។", "No enrollment record was found.";
    ExplainRecordPending => "កំពុងរង់ចាំកំណត់ត្រាពីក្រសួង។", "Waiting for the record from the ministry.";
    ExplainRecordUnavailable => "សេវារបស់ក្រសួងមិនទាន់ឆ្លើយតប។ យើងនឹងព្យាយាមម្តងទៀតដោយស្វ័យប្រវត្តិ។", "The ministry service has not answered yet. We will try again automatically.";

    // ---- Flags ----
    FlagSelfDeclaredNotInIdPoor => "បានប្រកាសថាគ្រួសារមានចំណូលទាប ប៉ុន្តែរកមិនឃើញក្នុង IDPoor", "Declared a low-income household, but not found in IDPoor";
    FlagSelfDeclaredNotInIdPoorHelp => "សូមពិនិត្យភស្តុតាងផ្សេងទៀត ឬណែនាំគ្រួសារឱ្យស្នើសុំការវាយតម្លៃ IDPoor តាមតម្រូវការ នៅសាលាឃុំ ឬសង្កាត់។", "Check other evidence, or refer the family to On-Demand IDPoor at the commune office.";
    FlagIdPoorExpired => "ប័ណ្ណ IDPoor ផុតសុពលភាព ត្រូវណែនាំអំពីការបន្ត", "IDPoor expired: renewal guidance needed";
    FlagEnrollmentNotActive => "ការចុះឈ្មោះសិក្សាមិនសកម្ម", "Enrollment not active";
    FlagServiceUnavailable => "សេវាក្រសួងមិនទាន់ឆ្លើយតប កំពុងព្យាយាមម្តងទៀត", "A ministry service is not responding; retrying";
    FlagRecordNotFound => "រកមិនឃើញកំណត់ត្រាមួយ", "A record was not found";
    FlagBacIIBelowMinimum => "និទ្ទេសបាក់ឌុបទាបជាងលក្ខខណ្ឌ", "BacII grade below the minimum";

    // ---- Priority ----
    PriorityHigh => "អាទិភាពខ្ពស់", "High priority";
    PriorityMedium => "អាទិភាពមធ្យម", "Medium priority";
    PriorityStandard => "អាទិភាពធម្មតា", "Standard priority";
    PriorityUndetermined => "មិនទាន់កំណត់អាទិភាព", "Priority not yet known";

    // ---- Decisions ----
    DecisionApprove => "អនុម័ត", "Approve";
    DecisionWaitlist => "ដាក់ក្នុងបញ្ជីរង់ចាំ", "Waitlist";
    DecisionReject => "មិនអនុម័ត", "Reject";
    DecisionRequestInfo => "ស្នើសុំព័ត៌មានបន្ថែម", "Request information";
    DecisionReasonLabel => "ហេតុផល (ចាំបាច់)", "Reason (required)";

    // ---- Timeline events ----
    EventCreated => "បានចាប់ផ្តើមពាក្យសុំ", "Application started";
    EventConsentGranted => "បានយល់ព្រមឱ្យស្នើសុំកំណត់ត្រា", "Consent given to request records";
    EventConsentRevoked => "បានដកការយល់ព្រម", "Consent withdrawn";
    EventRecordResolved => "បានទទួលកំណត់ត្រាពីក្រសួង", "A record arrived from a ministry";
    EventSubmitted => "បានដាក់ពាក្យសុំ", "Application submitted";
    EventVerificationStarted => "កំពុងផ្ទៀងផ្ទាត់កំណត់ត្រាជាមួយក្រសួង", "Checking records with the ministries";
    EventVerificationRetry => "សេវាក្រសួងមិនទាន់ឆ្លើយតប យើងនឹងព្យាយាមម្តងទៀត", "A ministry service has not answered; we will try again";
    EventVerificationCompleted => "បានផ្ទៀងផ្ទាត់កំណត់ត្រា និងបញ្ជូនទៅគណៈកម្មការ", "Records checked and sent to the committee";
    EventReverifyRequested => "គណៈកម្មការបានស្នើឱ្យពិនិត្យកំណត់ត្រាម្តងទៀត", "The committee asked to check the records again";
    EventInfoRequested => "គណៈកម្មការស្នើសុំព័ត៌មានបន្ថែម", "The committee asked for more information";
    EventInfoProvided => "បានផ្ញើព័ត៌មានបន្ថែម", "More information sent";
    EventApproved => "ពាក្យសុំត្រូវបានអនុម័ត", "Application approved";
    EventWaitlisted => "ពាក្យសុំត្រូវបានដាក់ក្នុងបញ្ជីរង់ចាំ", "Application waitlisted";
    EventRejected => "ពាក្យសុំមិនត្រូវបានអនុម័ត", "Application not approved";
    EventWithdrawn => "ពាក្យសុំត្រូវបានដកចេញ", "Application withdrawn";

    // ---- Consent ----
    ConsentPurposeIdPoor => "យើងនឹងស្នើសុំស្ថានភាព IDPoor របស់អ្នកពីក្រសួងផែនការ សម្រាប់តែអាហារូបករណ៍នេះប៉ុណ្ណោះ រហូតដល់ថ្ងៃទី {date}។", "We will ask the Ministry of Planning for your IDPoor status, only for this scholarship, until {date}.";
    ConsentPurposeBacII => "យើងនឹងស្នើសុំលទ្ធផលប្រឡងបាក់ឌុបរបស់អ្នកពីក្រសួងអប់រំ យុវជន និងកីឡា សម្រាប់តែអាហារូបករណ៍នេះប៉ុណ្ណោះ រហូតដល់ថ្ងៃទី {date}។", "We will ask the Ministry of Education, Youth and Sport for your BacII result, only for this scholarship, until {date}.";
    ConsentPurposeEnrollment => "យើងនឹងស្នើសុំព័ត៌មានចុះឈ្មោះចូលរៀនរបស់អ្នកពីគ្រឹះស្ថានឧត្តមសិក្សា សម្រាប់តែអាហារូបករណ៍នេះប៉ុណ្ណោះ រហូតដល់ថ្ងៃទី {date}។", "We will ask your university for your enrollment record, only for this scholarship, until {date}.";
    ConsentChannelSelf => "ផ្តល់ដោយអ្នកផ្ទាល់ តាម CamDigiKey", "Given by you, with CamDigiKey";
    ConsentChannelAssisted => "ផ្តល់ដោយមានមន្ត្រីជួយ និងអ្នកមានវត្តមាន", "Given with an officer's help, with you present";

    // ---- Who viewed my data ----
    AccessFetchIdPoor => "ScholarLink បានស្នើសុំស្ថានភាព IDPoor របស់អ្នកពីក្រសួងផែនការ", "ScholarLink asked the Ministry of Planning for your IDPoor status";
    AccessFetchBacII => "ScholarLink បានស្នើសុំលទ្ធផលបាក់ឌុបរបស់អ្នកពីក្រសួងអប់រំ យុវជន និងកីឡា", "ScholarLink asked the Ministry of Education, Youth and Sport for your BacII result";
    AccessFetchEnrollment => "ScholarLink បានស្នើសុំព័ត៌មានចុះឈ្មោះចូលរៀនរបស់អ្នកពីគ្រឹះស្ថានឧត្តមសិក្សា", "ScholarLink asked your university for your enrollment record";
    AccessCommitteeView => "អ្នកពិនិត្យនៃគណៈកម្មការបានបើកមើលពាក្យសុំរបស់អ្នក", "A committee reviewer opened your application";

    // ---- Errors (API `message_key`) ----
    ErrorUnauthorized => "សូមចូលគណនីម្តងទៀត។", "Please sign in again.";
    ErrorForbidden => "អ្នកមិនមានសិទ្ធិធ្វើសកម្មភាពនេះទេ។", "You don't have permission to do this.";
    ErrorNotFound => "យើងរកមិនឃើញអ្វីដែលអ្នកកំពុងស្វែងរកទេ។", "We couldn't find what you were looking for.";
    ErrorValidation => "សូមពិនិត្យព័ត៌មានដែលបានសម្គាល់។", "Please check the highlighted information.";
    ErrorInvalidCredentials => "អ៊ីមែល ឬពាក្យសម្ងាត់មិនត្រឹមត្រូវ។", "The email or password is not correct.";
    ErrorConsentRequired => "យើងត្រូវការការយល់ព្រមរបស់អ្នក មុនពេលស្នើសុំកំណត់ត្រាពីក្រសួង។", "We need your consent before we ask the ministries for your records.";
    ErrorConsentInactive => "ការយល់ព្រមនេះត្រូវបានដក ឬផុតកំណត់ហើយ។", "This consent has been withdrawn or has expired.";
    ErrorTransitionNotAllowed => "មិនអាចធ្វើសកម្មភាពនេះលើពាក្យសុំនៅពេលនេះបានទេ។", "This action isn't possible for this application right now.";
    ErrorReasonRequired => "សូមសរសេរហេតុផល។", "Please write a reason.";
    ErrorReasonTooLong => "ហេតុផលវែងពេក។ សូមសរសេរឱ្យខ្លីជាងនេះ។", "The reason is too long. Please shorten it.";
    ErrorConflict => "មានអ្នកផ្សេងទើបតែកែប្រែពាក្យសុំនេះ។ សូមផ្ទុកឡើងវិញ ដើម្បីមើលព័ត៌មានថ្មីបំផុត។", "Someone else just updated this application. Reload to see the latest version.";
    ErrorDeadlinePassed => "ផុតកំណត់ដាក់ពាក្យសម្រាប់អាហារូបករណ៍នេះហើយ។", "The deadline for this scholarship has passed.";
    ErrorAlreadyApplied => "អ្នកបានដាក់ពាក្យសុំអាហារូបករណ៍នេះរួចហើយ។", "You have already applied for this scholarship.";
    ErrorRateLimited => "ព្យាយាមច្រើនដងពេក។ សូមរង់ចាំបន្តិចសិន។", "Too many attempts. Please wait a moment.";
    ErrorServiceUnavailable => "សេវាមួយមិនអាចប្រើបានបណ្តោះអាសន្ន។ ពាក្យសុំរបស់អ្នកនៅតែមានសុវត្ថិភាព។", "A service is temporarily unavailable. Your application is safe.";
    ErrorInternal => "មានបញ្ហានៅខាងយើង។ សូមព្យាយាមម្តងទៀត។", "Something went wrong on our side. Please try again.";

    // ---- UI chrome and shared components ----
    UiLanguage => "ភាសា", "Language";
    UiSkipToContent => "រំលងទៅខ្លឹមសារ", "Skip to content";
    UiLoading => "កំពុងផ្ទុក…", "Loading…";
    UiTryAgain => "ព្យាយាមម្តងទៀត", "Try again";
    UiRetryNow => "ព្យាយាមឥឡូវនេះ", "Try now";
    UiDismiss => "បិទ", "Dismiss";
    UiContinue => "បន្ត", "Continue";
    UiBack => "ថយក្រោយ", "Back";
    UiOfflineTitle => "អ្នកមិនបានភ្ជាប់អ៊ីនធឺណិតទេ", "You’re offline";
    UiOfflineBody => "អ្វីដែលអ្នកបានបំពេញត្រូវបានរក្សាទុក។ យើងនឹងបន្តដោយស្វ័យប្រវត្តិ នៅពេលអ្នកភ្ជាប់វិញ។", "What you’ve entered is saved. We’ll carry on automatically when you’re back online.";
    UiLoadErrorTitle => "យើងមិនអាចបើកទំព័រនេះបានទេ", "We couldn’t load this page";
    UiCharCount => "{count} / {max} តួអក្សរ", "{count} / {max} characters";
    RecordNotFoundDetail => "ក្រសួងមិនមានកំណត់ត្រានេះសម្រាប់អ្នកទេ។ គណៈកម្មការនឹងពិនិត្យដោយផ្ទាល់ ហើយវាមិនបញ្ឈប់ពាក្យសុំរបស់អ្នកទេ។", "The ministry has no record of this for you. A reviewer will look at it, and it doesn’t stop your application.";
    RecordsProgress => "បានទទួល {done} ក្នុងចំណោម {total} កំណត់ត្រា", "{done} of {total} records received";
    TimelineTitle => "ដំណើរការពាក្យសុំ", "Application timeline";
    DecisionChooseOutcome => "ជ្រើសរើសការសម្រេច", "Choose a decision";
    DecisionReasonHint => "សិស្សនឹងឃើញហេតុផលនេះ។ សូមសរសេរឱ្យច្បាស់ និងគួរសម។", "The student will see this reason. Write it plainly and respectfully.";
    DecisionSubmit => "កត់ត្រាការសម្រេច", "Record decision";
    QueueEmptyTitle => "មិនមានពាក្យសុំដែលត្រូវនឹងតម្រងទាំងនេះទេ", "No applications match these filters";
    QueueEmptyBody => "សាកល្បងដកតម្រងមួយចេញ ឬស្វែងរកដោយឈ្មោះផ្សេង។", "Try removing a filter, or search for a different name.";
    QueueClearFilters => "សម្អាតតម្រង", "Clear filters";
    StudentNoApplicationsTitle => "អ្នកមិនទាន់បានដាក់ពាក្យសុំទេ", "You haven’t applied yet";
    StudentNoApplicationsBody => "ជ្រើសរើសអាហារូបករណ៍មួយ ដើម្បីចាប់ផ្តើម។ កំណត់ត្រារបស់អ្នកនឹងត្រូវបានស្នើសុំពីក្រសួង ដូច្នេះអ្នកមិនចាំបាច់ផ្ញើឯកសារទេ។", "Choose a scholarship to start. Your records come from the ministries, so there are no documents to send.";
    StudentBrowseScholarships => "មើលអាហារូបករណ៍", "See scholarships";

    // ---- Student flow (Phase 5) ----
    UiCancel => "បោះបង់", "Cancel";
    WelcomeBody => "ចូលដោយប្រើ CamDigiKey។ ដោយមានការយល់ព្រមពីអ្នក យើងស្នើសុំស្ថានភាព IDPoor លទ្ធផលបាក់ឌុប និងព័ត៌មានចុះឈ្មោះចូលរៀនរបស់អ្នកពីក្រសួង ដូច្នេះអ្នកមិនចាំបាច់ប្រមូលឯកសារទេ។", "Sign in with CamDigiKey. With your consent, we ask the ministries for your IDPoor status, BacII result and enrollment, so there are no papers to collect.";
    WelcomePrivacy => "អ្នកជាអ្នកសម្រេចថាត្រូវចែករំលែកអ្វីខ្លះ ហើយអ្នកអាចមើលថានរណាបានមើលទិន្នន័យរបស់អ្នកគ្រប់ពេល។", "You decide what is shared, and you can see who viewed your data at any time.";
    SignInProgress => "កំពុងចូលគណនី…", "Signing you in…";
    NavScholarships => "អាហារូបករណ៍", "Scholarships";
    NavPrivacy => "ឯកជនភាព", "Privacy";
    NavSettings => "ការកំណត់", "Settings";
    ProgramsEmptyTitle => "មិនទាន់មានអាហារូបករណ៍បើកទទួលពាក្យនៅពេលនេះទេ", "No scholarships are open right now";
    ProgramsEmptyBody => "អាហារូបករណ៍ថ្មីនឹងបង្ហាញនៅទីនេះភ្លាមៗ នៅពេលវាបើក។", "New scholarships appear here as soon as they open.";
    ProgramApplyBy => "ដាក់ពាក្យត្រឹមថ្ងៃទី {date}", "Apply by {date}";
    ProgramSeats => "{count} កន្លែង", "{count} places";
    ProgramProvider => "ផ្តល់ដោយ", "Offered by";
    ProgramDeadline => "ថ្ងៃផុតកំណត់", "Deadline";
    ProgramPlaces => "ចំនួនកន្លែង", "Places";
    ProgramWhoFor => "សម្រាប់អ្នកណា", "Who it’s for";
    ProgramRecordsTitle => "កំណត់ត្រាដែលយើងនឹងស្នើសុំ ដោយមានការយល់ព្រមពីអ្នក", "Records we’ll ask for, with your consent";
    ProgramNoDocuments => "អ្នកមិនចាំបាច់ផ្ញើឯកសារ រូបថត ឬលិខិតបញ្ជាក់ពីឃុំទេ។", "You don’t need to send documents, photos or commune letters.";
    ApplyStart => "ចាប់ផ្តើមដាក់ពាក្យ", "Start application";
    ApplicationYours => "ពាក្យសុំរបស់អ្នក", "Your application";
    ApplicationView => "មើលពាក្យសុំ", "View application";
    ApplicationContinue => "បន្តពាក្យសុំ", "Continue application";
    ConsentTitle => "តើអ្នកយល់ព្រមឱ្យយើងស្នើសុំកំណត់ត្រាទាំងនេះទេ?", "Do you agree to us asking for these records?";
    ConsentIntro => "ScholarLink ស្នើសុំពីក្រសួងនីមួយៗតាមរយៈ CamDX។ គ្មានព័ត៌មានផ្សេងទៀតត្រូវបានចែករំលែកទេ ហើយអ្នកអាចដកការយល់ព្រមវិញបាននៅក្នុងការកំណត់។", "ScholarLink asks each ministry through CamDX. Nothing else is shared, and you can withdraw your consent in Settings.";
    ConsentAgree => "យល់ព្រម និងស្នើសុំកំណត់ត្រា", "Agree and fetch my records";
    RecordsTitle => "កំណត់ត្រារបស់អ្នក", "Your records";
    RecordsIntro => "យើងកំពុងស្នើសុំពីក្រសួងឥឡូវនេះ។ ជាធម្មតាវាចំណាយពេលតែប៉ុន្មានវិនាទីប៉ុណ្ណោះ។", "We’re asking the ministries now. It usually takes a few seconds.";
    RecordsWaitingNote => "សេវាក្រសួងមួយមិនទាន់ឆ្លើយតបទេ។ អ្នកនៅតែអាចដាក់ពាក្យបាន។ យើងនឹងព្យាយាមម្តងទៀតដោយស្វ័យប្រវត្តិ ហើយពាក្យសុំរបស់អ្នករង់ចាំដោយសុវត្ថិភាព។", "One ministry service isn’t answering yet. You can still apply: we’ll keep trying automatically, and your application waits safely.";
    SubmitTitle => "ពិនិត្យ និងដាក់ពាក្យ", "Check and submit";
    DeclarationTitle => "អំពីគ្រួសាររបស់អ្នក", "About your household";
    DeclarationLowIncomeHint => "គណៈកម្មការប្រៀបធៀបចម្លើយនេះជាមួយកំណត់ត្រា IDPoor របស់អ្នក។", "The committee compares this with your IDPoor record.";
    DeclarationStatement => "អ្វីដែលអ្នកចង់ឱ្យគណៈកម្មការដឹង (មិនចាំបាច់)", "Anything you want the committee to know (optional)";
    SubmitAction => "ដាក់ពាក្យសុំ", "Submit application";
    SubmitNote => "បន្ទាប់ពីអ្នកដាក់ពាក្យ គណៈកម្មការពិនិត្យកំណត់ត្រាដែលបានផ្ទៀងផ្ទាត់របស់អ្នក។ អ្នកនឹងឃើញរាល់ការផ្លាស់ប្តូរនៅទីនេះ។", "After you submit, the committee reviews your verified records. You’ll see every update here.";
    StatusSubmittedOn => "បានដាក់ពាក្យនៅថ្ងៃទី {date}", "Submitted on {date}";
    StatusVerifyingNote => "យើងកំពុងរង់ចាំសេវាក្រសួងមួយ។ អ្នកមិនចាំបាច់ធ្វើអ្វីទេ យើងនឹងព្យាយាមម្តងទៀតដោយស្វ័យប្រវត្តិ។", "We’re waiting on a ministry service. There’s nothing you need to do: we’ll keep trying.";
    StatusUnderReviewNote => "គណៈកម្មការកំពុងពិនិត្យពាក្យសុំរបស់អ្នក។ អ្នកនឹងឃើញការសម្រេចនៅទីនេះ។", "The committee is reviewing your application. You’ll see the decision here.";
    DecisionReasonTitle => "ហេតុផលរបស់គណៈកម្មការ", "The committee’s reason";
    AccessLogTitle => "អ្នកដែលបានមើលទិន្នន័យរបស់ខ្ញុំ", "Who viewed my data";
    AccessLogIntro => "រាល់ពេលដែល ScholarLink ឬគណៈកម្មការមើលកំណត់ត្រារបស់អ្នក វាបង្ហាញនៅទីនេះ។", "Every time ScholarLink or the committee looks at your records, it shows here.";
    AccessLogEmptyTitle => "មិនទាន់មាននរណាមើលទិន្នន័យរបស់អ្នកនៅឡើយទេ", "No one has viewed your data yet";
    AccessLogEmptyBody => "នៅពេល ScholarLink ស្នើសុំកំណត់ត្រាពីក្រសួង ឬអ្នកពិនិត្យបើកពាក្យសុំរបស់អ្នក អ្នកនឹងឃើញវានៅទីនេះ។", "When ScholarLink asks a ministry for a record, or a reviewer opens your application, you’ll see it here.";
    AccessNoAnswer => "ក្រសួងមិនបានឆ្លើយតបទេ", "The ministry didn’t answer";
    ConsentsTitle => "ការយល់ព្រមរបស់អ្នក", "Your consents";
    ConsentsEmpty => "អ្នកមិនទាន់បានផ្តល់ការយល់ព្រមនៅឡើយទេ។", "You haven’t given consent yet.";
    ConsentInForceUntil => "មានសុពលភាពរហូតដល់ថ្ងៃទី {date}", "In force until {date}";
    ConsentWithdrawnOn => "បានដកនៅថ្ងៃទី {date}", "Withdrawn on {date}";
    ConsentWithdraw => "ដកការយល់ព្រម", "Withdraw consent";
    ConsentWithdrawConfirm => "ScholarLink នឹងឈប់ស្នើសុំកំណត់ត្រាទាំងនេះពីក្រសួង។ កំណត់ត្រាដែលបានទទួលរួចនៅតែភ្ជាប់ជាមួយពាក្យសុំរបស់អ្នក។", "ScholarLink will stop asking the ministries for these records. Records already received stay with your application.";
    ConsentWithdrawYes => "ដកការយល់ព្រម", "Yes, withdraw";
    SignedInAs => "បានចូលជា {name}", "Signed in as {name}";
    SignOut => "ចាកចេញ", "Sign out";
}

/// The message in `lang`.
pub const fn t(lang: Lang, key: MsgKey) -> &'static str {
    match lang {
        Lang::Km => key.km(),
        Lang::En => key.en(),
    }
}

/// The message in `lang` with `{name}` placeholders filled from `args`.
pub fn tf(lang: Lang, key: MsgKey, args: &[(&str, &str)]) -> String {
    let mut out = t(lang, key).to_owned();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// Names of the `{placeholders}` in a message template, in order.
pub fn placeholders(template: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else { break };
        names.push(&after[..end]);
        rest = &after[end + 1..];
    }
    names
}

const MONTHS_KM: [&str; 12] = [
    "មករា",
    "កុម្ភៈ",
    "មីនា",
    "មេសា",
    "ឧសភា",
    "មិថុនា",
    "កក្កដា",
    "សីហា",
    "កញ្ញា",
    "តុលា",
    "វិច្ឆិកា",
    "ធ្នូ",
];
const MONTHS_EN: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Short month name.
pub fn month_name(lang: Lang, month: Month) -> &'static str {
    let i = usize::from(u8::from(month)) - 1;
    match lang {
        Lang::Km => MONTHS_KM[i],
        Lang::En => MONTHS_EN[i],
    }
}

/// `12 ធ្នូ 2026` / `12 Dec 2026`.
pub fn format_date(lang: Lang, date: Date) -> String {
    format!(
        "{} {} {}",
        date.day(),
        month_name(lang, date.month()),
        date.year()
    )
}

/// Cambodia time (ICT, UTC+7, no daylight saving).
pub const ICT: UtcOffset = match UtcOffset::from_hms(7, 0, 0) {
    Ok(offset) => offset,
    Err(_) => UtcOffset::UTC,
};

/// `10:42`, in Cambodia time.
pub fn format_time(at: OffsetDateTime) -> String {
    let local = at.to_offset(ICT);
    format!("{:02}:{:02}", local.hour(), local.minute())
}

/// `12 ធ្នូ 2026 10:42` / `12 Dec 2026 10:42`, in Cambodia time.
pub fn format_date_time(lang: Lang, at: OffsetDateTime) -> String {
    let local = at.to_offset(ICT);
    format!("{} {}", format_date(lang, local.date()), format_time(local))
}

// ---- Labels for domain enums ----

impl ApplicationStatus {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::Draft => MsgKey::StatusDraft,
            Self::Submitted => MsgKey::StatusSubmitted,
            Self::Verifying => MsgKey::StatusVerifying,
            Self::UnderReview => MsgKey::StatusUnderReview,
            Self::NeedsInfo => MsgKey::StatusNeedsInfo,
            Self::Approved => MsgKey::StatusApproved,
            Self::Waitlisted => MsgKey::StatusWaitlisted,
            Self::Rejected => MsgKey::StatusRejected,
            Self::Withdrawn => MsgKey::StatusWithdrawn,
        }
    }
}

impl Role {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::Student => MsgKey::RoleStudent,
            Self::Reviewer => MsgKey::RoleReviewer,
            Self::Chair => MsgKey::RoleChair,
            Self::Officer => MsgKey::RoleOfficer,
            Self::System => MsgKey::RoleSystem,
        }
    }
}

impl RecordKind {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::IdPoor => MsgKey::RecordIdPoor,
            Self::BacII => MsgKey::RecordBacII,
            Self::Enrollment => MsgKey::RecordEnrollment,
        }
    }

    /// Plain-language consent sentence; fill `{date}` with [`tf`].
    pub const fn consent_purpose(self) -> MsgKey {
        match self {
            Self::IdPoor => MsgKey::ConsentPurposeIdPoor,
            Self::BacII => MsgKey::ConsentPurposeBacII,
            Self::Enrollment => MsgKey::ConsentPurposeEnrollment,
        }
    }

    /// "Who viewed my data" line for a CamDX fetch of this record.
    pub const fn access_fetch(self) -> MsgKey {
        match self {
            Self::IdPoor => MsgKey::AccessFetchIdPoor,
            Self::BacII => MsgKey::AccessFetchBacII,
            Self::Enrollment => MsgKey::AccessFetchEnrollment,
        }
    }
}

impl Ministry {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::Planning => MsgKey::MinistryPlanning,
            Self::Education => MsgKey::MinistryEducation,
            Self::HigherEducation => MsgKey::MinistryHigherEducation,
        }
    }
}

impl LookupState {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::Pending => MsgKey::LookupPending,
            Self::Verified => MsgKey::LookupVerified,
            Self::NotFound => MsgKey::LookupNotFound,
            Self::Unavailable => MsgKey::LookupUnavailable,
        }
    }
}

impl UnavailableReason {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::Timeout => MsgKey::UnavailableTimeout,
            Self::ServiceError => MsgKey::UnavailableServiceError,
            Self::CircuitOpen => MsgKey::UnavailableCircuitOpen,
            Self::BadResponse => MsgKey::UnavailableBadResponse,
        }
    }
}

impl PovertyLevel {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::Level1 => MsgKey::PovertyLevel1,
            Self::Level2 => MsgKey::PovertyLevel2,
        }
    }
}

impl IdPoorStatus {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::Eligible => MsgKey::IdPoorEligible,
            Self::Pending => MsgKey::IdPoorPending,
            Self::NotEligible => MsgKey::IdPoorNotEligible,
            Self::Expired => MsgKey::IdPoorExpired,
        }
    }
}

impl EnrollmentStatus {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::Active => MsgKey::EnrollmentActive,
            Self::Deferred => MsgKey::EnrollmentDeferred,
            Self::Withdrawn => MsgKey::EnrollmentWithdrawn,
        }
    }
}

impl RuleId {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::IdPoorStatus => MsgKey::RuleIdPoor,
            Self::BacIIMinimumGrade => MsgKey::RuleBacII,
            Self::EnrollmentActive => MsgKey::RuleEnrollment,
        }
    }
}

impl CheckOutcome {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::Pass => MsgKey::OutcomePass,
            Self::Fail => MsgKey::OutcomeFail,
            Self::Missing => MsgKey::OutcomeMissing,
            Self::NeedsHuman => MsgKey::OutcomeNeedsHuman,
        }
    }
}

impl Flag {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::SelfDeclaredLowIncomeButNotInIdPoor => MsgKey::FlagSelfDeclaredNotInIdPoor,
            Self::IdPoorExpired => MsgKey::FlagIdPoorExpired,
            Self::EnrollmentNotActive => MsgKey::FlagEnrollmentNotActive,
            Self::ServiceUnavailable { .. } => MsgKey::FlagServiceUnavailable,
            Self::RecordNotFound { .. } => MsgKey::FlagRecordNotFound,
            Self::BacIIBelowMinimum => MsgKey::FlagBacIIBelowMinimum,
        }
    }

    /// Optional guidance shown under the flag.
    pub const fn help(self) -> Option<MsgKey> {
        match self {
            Self::SelfDeclaredLowIncomeButNotInIdPoor => {
                Some(MsgKey::FlagSelfDeclaredNotInIdPoorHelp)
            }
            Self::IdPoorExpired => Some(MsgKey::ExplainIdPoorExpired),
            _ => None,
        }
    }
}

impl PriorityBand {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::High => MsgKey::PriorityHigh,
            Self::Medium => MsgKey::PriorityMedium,
            Self::Standard => MsgKey::PriorityStandard,
            Self::Undetermined => MsgKey::PriorityUndetermined,
        }
    }
}

impl DecisionOutcome {
    pub const fn label(self) -> MsgKey {
        match self {
            Self::Approve => MsgKey::DecisionApprove,
            Self::Waitlist => MsgKey::DecisionWaitlist,
            Self::Reject => MsgKey::DecisionReject,
        }
    }
}

impl EventKind {
    pub const fn label(&self) -> MsgKey {
        match self {
            Self::Created => MsgKey::EventCreated,
            Self::ConsentGranted { .. } => MsgKey::EventConsentGranted,
            Self::ConsentRevoked => MsgKey::EventConsentRevoked,
            Self::RecordResolved { .. } => MsgKey::EventRecordResolved,
            Self::Submitted => MsgKey::EventSubmitted,
            Self::VerificationStarted => MsgKey::EventVerificationStarted,
            Self::VerificationRetryScheduled { .. } => MsgKey::EventVerificationRetry,
            Self::VerificationCompleted => MsgKey::EventVerificationCompleted,
            Self::ReverifyRequested => MsgKey::EventReverifyRequested,
            Self::InfoRequested { .. } => MsgKey::EventInfoRequested,
            Self::InfoProvided { .. } => MsgKey::EventInfoProvided,
            Self::Decided { outcome, .. } => match outcome {
                DecisionOutcome::Approve => MsgKey::EventApproved,
                DecisionOutcome::Waitlist => MsgKey::EventWaitlisted,
                DecisionOutcome::Reject => MsgKey::EventRejected,
            },
            Self::Withdrawn => MsgKey::EventWithdrawn,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use time::macros::{date, datetime};

    #[test]
    fn every_message_is_non_empty_in_both_languages() {
        for key in MsgKey::ALL {
            assert!(!key.km().trim().is_empty(), "{key:?} km");
            assert!(!key.en().trim().is_empty(), "{key:?} en");
        }
    }

    #[test]
    fn placeholders_match_between_languages() {
        for key in MsgKey::ALL {
            let km: HashSet<_> = placeholders(key.km()).into_iter().collect();
            let en: HashSet<_> = placeholders(key.en()).into_iter().collect();
            assert_eq!(km, en, "{key:?}");
        }
    }

    #[test]
    fn khmer_strings_contain_khmer_script_except_names() {
        let latin_ok: HashSet<MsgKey> = [MsgKey::AppName, MsgKey::LanguageEn].into();
        for key in MsgKey::ALL {
            if latin_ok.contains(key) {
                continue;
            }
            let has_khmer = key
                .km()
                .chars()
                .any(|c| ('\u{1780}'..='\u{17FF}').contains(&c));
            assert!(has_khmer, "{key:?} km looks untranslated: {}", key.km());
        }
    }

    #[test]
    fn copy_respects_dignity_rules() {
        for key in MsgKey::ALL {
            let en = key.en().to_lowercase();
            assert!(!en.contains("poor student"), "{key:?}");
            assert!(!en.contains("very poor"), "{key:?}");
        }
    }

    #[test]
    fn tf_fills_named_placeholders() {
        let s = tf(
            Lang::En,
            MsgKey::StepOfTotal,
            &[("step", "2"), ("total", "4")],
        );
        assert_eq!(s, "Step 2 of 4");
        let s = tf(
            Lang::Km,
            MsgKey::StepOfTotal,
            &[("step", "2"), ("total", "4")],
        );
        assert_eq!(s, "ជំហានទី 2 នៃ 4");
        let s = tf(
            Lang::En,
            MsgKey::ConsentPurposeIdPoor,
            &[("date", &format_date(Lang::En, date!(2027 - 03 - 31)))],
        );
        assert_eq!(
            s,
            "We will ask the Ministry of Planning for your IDPoor status, only for this scholarship, until 31 Mar 2027."
        );
    }

    #[test]
    fn dates_and_times_format_per_language() {
        assert_eq!(format_date(Lang::Km, date!(2026 - 12 - 12)), "12 ធ្នូ 2026");
        assert_eq!(format_date(Lang::En, date!(2026 - 12 - 12)), "12 Dec 2026");
        assert_eq!(format_date(Lang::Km, date!(2027 - 01 - 05)), "5 មករា 2027");
        // 03:42 UTC is 10:42 in Phnom Penh.
        assert_eq!(format_time(datetime!(2026-12-12 03:42 UTC)), "10:42");
        assert_eq!(
            format_date_time(Lang::En, datetime!(2026-12-12 20:05 UTC)),
            "13 Dec 2026 03:05"
        );
    }

    #[test]
    fn lang_tags_round_trip() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_tag(lang.tag()), Some(lang));
        }
        assert_eq!(Lang::from_tag("en-US"), Some(Lang::En));
        assert_eq!(Lang::from_tag("km_KH"), Some(Lang::Km));
        assert_eq!(Lang::from_tag("fr"), None);
        assert_eq!(Lang::default(), Lang::Km);
    }

    #[test]
    fn msg_keys_serialize_as_snake_case() {
        assert_eq!(
            serde_json::to_value(MsgKey::ErrorConsentRequired).unwrap(),
            "error_consent_required"
        );
    }
}
