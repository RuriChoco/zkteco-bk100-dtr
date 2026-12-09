#include "models.h"

#include <algorithm>

namespace bk100 {

namespace {

QString toQString(const rust::String& s) {
    return QString::fromUtf8(s.data(), static_cast<int>(s.size()));
}

int compareNaturalId(const QString& a, const QString& b) {
    bool a_ok = false;
    bool b_ok = false;
    const qulonglong a_num = a.trimmed().toULongLong(&a_ok);
    const qulonglong b_num = b.trimmed().toULongLong(&b_ok);
    if (a_ok && b_ok) {
        if (a_num < b_num) return -1;
        if (a_num > b_num) return 1;
        return 0;
    }
    return QString::compare(a, b, Qt::CaseInsensitive);
}

} // namespace

EmployeeModel::EmployeeModel(QObject* parent) : QAbstractTableModel(parent) {}

int EmployeeModel::rowCount(const QModelIndex& parent) const {
    return parent.isValid() ? 0 : view_rows_.size();
}

int EmployeeModel::columnCount(const QModelIndex& parent) const {
    return parent.isValid() ? 0 : ColCount;
}

QVariant EmployeeModel::headerData(int section, Qt::Orientation orientation, int role) const {
    if (orientation != Qt::Horizontal || role != Qt::DisplayRole) {
        return {};
    }
    QString title;
    switch (section) {
    case ColUserId: title = QStringLiteral("Employee ID"); break;
    case ColName: title = QStringLiteral("Device Name"); break;
    case ColFullLegalName: title = QStringLiteral("Full Legal Name"); break;
    case ColRole: title = QStringLiteral("Role"); break;
    case ColBiometrics: title = QStringLiteral("Biometrics"); break;
    case ColStatus: title = QStringLiteral("Status"); break;
    default: return {};
    }
    if (columnKeyFor(section) == sort_column_) {
        title += sort_ascending_ ? QStringLiteral(" ▲") : QStringLiteral(" ▼");
    }
    return title;
}

QString EmployeeModel::columnKeyFor(int column) const {
    switch (column) {
    case ColUserId: return QStringLiteral("userId");
    case ColName: return QStringLiteral("name");
    case ColFullLegalName: return QStringLiteral("fullLegalName");
    case ColRole: return QStringLiteral("roleLabel");
    case ColBiometrics: return QStringLiteral("biometrics");
    case ColStatus: return QStringLiteral("status");
    default: return QStringLiteral("userId");
    }
}

QVariant EmployeeModel::data(const QModelIndex& index, int role) const {
    if (!index.isValid() || index.row() < 0 || index.row() >= view_rows_.size()) {
        return {};
    }
    const Item& item = view_rows_[index.row()];
    if (role == Qt::DisplayRole) {
        switch (index.column()) {
        case ColUserId: return item.userId;
        case ColName: return item.name.isEmpty() ? QStringLiteral("(No name set)") : item.name;
        case ColFullLegalName: {
            const QString eff = !item.fullLegalName.isEmpty() ? item.fullLegalName : item.name;
            return eff.isEmpty() ? QStringLiteral("(No name set)") : eff;
        }
        case ColRole: return item.roleLabel;
        case ColBiometrics: return item.biometrics;
        case ColStatus: return item.status;
        default: return {};
        }
    }
    switch (role) {
    case UidRole: return item.uid;
    case UserIdRole: return item.userId;
    case NameRole: return item.name;
    case FullLegalNameRole: return item.fullLegalName;
    case PrivilegeRole: return item.privilege;
    case RoleLabelRole: return item.roleLabel;
    case PasswordRole: return item.password;
    case CardRole: return item.card;
    case GroupRole: return item.group;
    case BiometricsRole: return item.biometrics;
    case BiometricsTechRole: return item.biometricsTech;
    case HasBiometricsRole: return item.hasBiometrics;
    case StatusRole: return item.status;
    case HasErrorRole: return item.hasError;
    case HasWarningRole: return item.hasWarning;
    case HexDumpRole: return item.hexDump;
    case IsSelectedRole: return selected_uids_.contains(item.uid);
    default: return {};
    }
}

QHash<int, QByteArray> EmployeeModel::roleNames() const {
    return {
        {Qt::DisplayRole, "display"},
        {UidRole, "uid"},
        {UserIdRole, "userId"},
        {NameRole, "name"},
        {FullLegalNameRole, "fullLegalName"},
        {PrivilegeRole, "privilege"},
        {RoleLabelRole, "roleLabel"},
        {PasswordRole, "password"},
        {CardRole, "card"},
        {GroupRole, "group"},
        {BiometricsRole, "biometrics"},
        {BiometricsTechRole, "biometricsTech"},
        {HasBiometricsRole, "hasBiometrics"},
        {StatusRole, "status"},
        {HasErrorRole, "hasError"},
        {HasWarningRole, "hasWarning"},
        {HexDumpRole, "hexDump"},
        {IsSelectedRole, "isSelected"},
    };
}

void EmployeeModel::setRows(const rust::Vec<EmployeeRow>& rows) {
    all_rows_.clear();
    all_rows_.reserve(static_cast<int>(rows.size()));
    for (const auto& r : rows) {
        Item item;
        item.uid = static_cast<int>(r.uid);
        item.userId = toQString(r.user_id);
        item.name = toQString(r.name);
        item.fullLegalName = toQString(r.full_legal_name);
        item.privilege = static_cast<int>(r.privilege);
        item.roleLabel = toQString(r.role_label);
        item.password = toQString(r.password);
        item.card = static_cast<qulonglong>(r.card);
        item.group = static_cast<int>(r.group);
        item.biometrics = toQString(r.biometrics);
        item.biometricsTech = toQString(r.biometrics_tech);
        item.hasBiometrics = r.has_biometrics;
        item.status = toQString(r.status);
        item.hasError = r.has_error;
        item.hasWarning = r.has_warning;
        item.hexDump = toQString(r.hex_dump);
        all_rows_.push_back(item);
    }
    rebuildView();
}

void EmployeeModel::setSearchQuery(const QString& query) {
    const QString trimmed = query.trimmed();
    if (search_query_ == trimmed) {
        return;
    }
    search_query_ = trimmed;
    emit filterChanged();
    rebuildView();
}

void EmployeeModel::setSortColumn(const QString& column, bool ascending) {
    if (sort_column_ == column && sort_ascending_ == ascending) {
        return;
    }
    sort_column_ = column;
    sort_ascending_ = ascending;
    emit filterChanged();
    emit headerDataChanged(Qt::Horizontal, 0, ColCount - 1);
    rebuildView();
}

void EmployeeModel::rebuildView() {
    beginResetModel();
    view_rows_.clear();
    for (const Item& item : all_rows_) {
        if (!search_query_.isEmpty()) {
            const bool match = item.userId.contains(search_query_, Qt::CaseInsensitive) ||
                               item.name.contains(search_query_, Qt::CaseInsensitive) ||
                               item.fullLegalName.contains(search_query_, Qt::CaseInsensitive) ||
                               item.roleLabel.contains(search_query_, Qt::CaseInsensitive);
            if (!match) {
                continue;
            }
        }
        view_rows_.push_back(item);
    }

    std::stable_sort(view_rows_.begin(), view_rows_.end(), [this](const Item& a, const Item& b) {
        int cmp = 0;
        if (sort_column_ == QLatin1String("userId")) {
            cmp = compareNaturalId(a.userId, b.userId);
        } else if (sort_column_ == QLatin1String("name")) {
            cmp = QString::compare(a.name, b.name, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("fullLegalName")) {
            const QString eff_a = !a.fullLegalName.isEmpty() ? a.fullLegalName : a.name;
            const QString eff_b = !b.fullLegalName.isEmpty() ? b.fullLegalName : b.name;
            cmp = QString::compare(eff_a, eff_b, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("roleLabel")) {
            cmp = QString::compare(a.roleLabel, b.roleLabel, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("biometrics")) {
            cmp = QString::compare(a.biometrics, b.biometrics, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("status")) {
            cmp = QString::compare(a.status, b.status, Qt::CaseInsensitive);
        } else {
            cmp = (a.uid < b.uid) ? -1 : (a.uid > b.uid ? 1 : 0);
        }
        if (cmp == 0) {
            cmp = (a.uid < b.uid) ? -1 : (a.uid > b.uid ? 1 : 0);
        }
        return sort_ascending_ ? (cmp < 0) : (cmp > 0);
    });

    // Prune any selected UIDs no longer visible in the filtered view.
    QSet<int> visible_uids;
    visible_uids.reserve(view_rows_.size());
    for (const Item& item : view_rows_) {
        visible_uids.insert(item.uid);
    }
    selected_uids_.intersect(visible_uids);
    if (selected_uids_.isEmpty()) {
        anchor_index_ = -1;
        active_index_ = -1;
    } else if (active_index_ < 0 || active_index_ >= view_rows_.size() ||
               !selected_uids_.contains(view_rows_[active_index_].uid)) {
        active_index_ = -1;
        for (int i = 0; i < view_rows_.size(); ++i) {
            if (selected_uids_.contains(view_rows_[i].uid)) {
                active_index_ = i;
                break;
            }
        }
        anchor_index_ = active_index_;
    }

    endResetModel();
    emit countChanged();
    emit selectionChanged();
}

void EmployeeModel::notifySelectionChanged() {
    if (!view_rows_.isEmpty()) {
        emit dataChanged(
            index(0, 0), index(view_rows_.size() - 1, ColCount - 1), QList<int>{IsSelectedRole});
    }
    emit selectionChanged();
}

void EmployeeModel::selectSingle(int row) {
    if (row < 0 || row >= view_rows_.size()) {
        clearSelection();
        return;
    }
    selected_uids_.clear();
    selected_uids_.insert(view_rows_[row].uid);
    anchor_index_ = row;
    active_index_ = row;
    notifySelectionChanged();
}

void EmployeeModel::toggleSelect(int row) {
    if (row < 0 || row >= view_rows_.size()) {
        return;
    }
    const int uid = view_rows_[row].uid;
    if (selected_uids_.contains(uid)) {
        selected_uids_.remove(uid);
        if (active_index_ == row) {
            active_index_ = -1;
            for (int i = 0; i < view_rows_.size(); ++i) {
                if (selected_uids_.contains(view_rows_[i].uid)) {
                    active_index_ = i;
                    break;
                }
            }
        }
    } else {
        selected_uids_.insert(uid);
        active_index_ = row;
    }
    anchor_index_ = row;
    notifySelectionChanged();
}

void EmployeeModel::selectRange(int row) {
    if (row < 0 || row >= view_rows_.size()) {
        return;
    }
    const int start = (anchor_index_ >= 0 && anchor_index_ < view_rows_.size()) ? anchor_index_ : 0;
    const int lo = std::min(start, row);
    const int hi = std::max(start, row);
    selected_uids_.clear();
    for (int i = lo; i <= hi; ++i) {
        selected_uids_.insert(view_rows_[i].uid);
    }
    if (anchor_index_ < 0 || anchor_index_ >= view_rows_.size()) {
        anchor_index_ = start;
    }
    active_index_ = row;
    notifySelectionChanged();
}

void EmployeeModel::selectAll() {
    selected_uids_.clear();
    for (const Item& item : view_rows_) {
        selected_uids_.insert(item.uid);
    }
    if (!view_rows_.isEmpty()) {
        anchor_index_ = 0;
        active_index_ = view_rows_.size() - 1;
    } else {
        anchor_index_ = -1;
        active_index_ = -1;
    }
    notifySelectionChanged();
}

void EmployeeModel::clearSelection() {
    if (selected_uids_.isEmpty() && anchor_index_ == -1 && active_index_ == -1) {
        return;
    }
    selected_uids_.clear();
    anchor_index_ = -1;
    active_index_ = -1;
    notifySelectionChanged();
}

void EmployeeModel::ensureRowSelected(int row) {
    if (row < 0 || row >= view_rows_.size()) {
        return;
    }
    if (!selected_uids_.contains(view_rows_[row].uid)) {
        selectSingle(row);
    } else {
        active_index_ = row;
        emit selectionChanged();
    }
}

QVariantList EmployeeModel::selectedUids() const {
    QVariantList out;
    for (const Item& item : view_rows_) {
        if (selected_uids_.contains(item.uid)) {
            out.push_back(item.uid);
        }
    }
    return out;
}

QString EmployeeModel::selectedUserIdsText() const {
    QStringList ids;
    for (const Item& item : view_rows_) {
        if (selected_uids_.contains(item.uid)) {
            ids.push_back(item.userId);
        }
    }
    return ids.join(QStringLiteral("\n"));
}

int EmployeeModel::selectedBiometricCount() const {
    int count = 0;
    for (const Item& item : view_rows_) {
        if (selected_uids_.contains(item.uid) && item.hasBiometrics) {
            ++count;
        }
    }
    return count;
}

QVariantMap EmployeeModel::firstSelectedRow() const {
    if (active_index_ >= 0 && active_index_ < view_rows_.size() &&
        selected_uids_.contains(view_rows_[active_index_].uid)) {
        return toMap(view_rows_[active_index_]);
    }
    for (const Item& item : view_rows_) {
        if (selected_uids_.contains(item.uid)) {
            return toMap(item);
        }
    }
    return {};
}

QVariantMap EmployeeModel::toMap(const Item& item) {
    return {
        {QStringLiteral("uid"), item.uid},
        {QStringLiteral("userId"), item.userId},
        {QStringLiteral("name"), item.name},
        {QStringLiteral("fullLegalName"), item.fullLegalName},
        {QStringLiteral("privilege"), item.privilege},
        {QStringLiteral("roleLabel"), item.roleLabel},
        {QStringLiteral("password"), item.password},
        {QStringLiteral("card"), item.card},
        {QStringLiteral("group"), item.group},
        {QStringLiteral("biometrics"), item.biometrics},
        {QStringLiteral("biometricsTech"), item.biometricsTech},
        {QStringLiteral("hasBiometrics"), item.hasBiometrics},
        {QStringLiteral("status"), item.status},
        {QStringLiteral("hasError"), item.hasError},
        {QStringLiteral("hasWarning"), item.hasWarning},
        {QStringLiteral("hexDump"), item.hexDump},
    };
}

QVariantMap EmployeeModel::rowAt(int index) const {
    if (index < 0 || index >= view_rows_.size()) {
        return {};
    }
    return toMap(view_rows_[index]);
}

int EmployeeModel::indexOfUid(int uid) const {
    for (int i = 0; i < view_rows_.size(); ++i) {
        if (view_rows_[i].uid == uid) {
            return i;
        }
    }
    return -1;
}

FindingModel::FindingModel(QObject* parent) : QAbstractListModel(parent) {}

int FindingModel::rowCount(const QModelIndex& parent) const {
    return parent.isValid() ? 0 : rows_.size();
}

QVariant FindingModel::data(const QModelIndex& index, int role) const {
    if (!index.isValid() || index.row() < 0 || index.row() >= rows_.size()) {
        return {};
    }
    const Item& item = rows_[index.row()];
    switch (role) {
    case SeverityRole: return item.severity;
    case CodeRole: return item.code;
    case MessageRole: return item.message;
    case UidRole: return item.uid;
    case RowIndexRole: return item.rowIndex;
    default: return {};
    }
}

QHash<int, QByteArray> FindingModel::roleNames() const {
    return {
        {SeverityRole, "severity"},
        {CodeRole, "code"},
        {MessageRole, "message"},
        {UidRole, "uid"},
        {RowIndexRole, "rowIndex"},
    };
}

void FindingModel::setRows(const rust::Vec<FindingItem>& rows) {
    beginResetModel();
    rows_.clear();
    rows_.reserve(static_cast<int>(rows.size()));
    for (const auto& r : rows) {
        rows_.push_back(Item{
            toQString(r.severity),
            toQString(r.code),
            toQString(r.message),
            static_cast<int>(r.uid),
            r.row_index,
        });
    }
    endResetModel();
    emit countChanged();
}

int FindingModel::firstProblemUid() const {
    for (const Item& item : rows_) {
        if (item.uid > 0 && item.severity == QLatin1String("error")) {
            return item.uid;
        }
    }
    for (const Item& item : rows_) {
        if (item.uid > 0 && item.severity == QLatin1String("warning")) {
            return item.uid;
        }
    }
    return 0;
}

FileInventoryModel::FileInventoryModel(QObject* parent) : QAbstractListModel(parent) {}

int FileInventoryModel::rowCount(const QModelIndex& parent) const {
    return parent.isValid() ? 0 : rows_.size();
}

QVariant FileInventoryModel::data(const QModelIndex& index, int role) const {
    if (!index.isValid() || index.row() < 0 || index.row() >= rows_.size()) {
        return {};
    }
    const Item& item = rows_[index.row()];
    switch (role) {
    case NameRole: return item.name;
    case SizeBytesRole: return item.sizeBytes;
    default: return {};
    }
}

QHash<int, QByteArray> FileInventoryModel::roleNames() const {
    return {{NameRole, "name"}, {SizeBytesRole, "sizeBytes"}};
}

void FileInventoryModel::setRows(const rust::Vec<FileInventoryItem>& rows) {
    beginResetModel();
    rows_.clear();
    rows_.reserve(static_cast<int>(rows.size()));
    for (const auto& r : rows) {
        rows_.push_back(Item{toQString(r.name), static_cast<qulonglong>(r.size_bytes)});
    }
    endResetModel();
    emit countChanged();
}

PreflightModel::PreflightModel(QObject* parent) : QAbstractListModel(parent) {}

int PreflightModel::rowCount(const QModelIndex& parent) const {
    return parent.isValid() ? 0 : rows_.size();
}

QVariant PreflightModel::data(const QModelIndex& index, int role) const {
    if (!index.isValid() || index.row() < 0 || index.row() >= rows_.size()) {
        return {};
    }
    const Item& item = rows_[index.row()];
    switch (role) {
    case SeverityRole: return item.severity;
    case CodeRole: return item.code;
    case MessageRole: return item.message;
    default: return {};
    }
}

QHash<int, QByteArray> PreflightModel::roleNames() const {
    return {{SeverityRole, "severity"}, {CodeRole, "code"}, {MessageRole, "message"}};
}

void PreflightModel::setRows(const rust::Vec<PreflightItem>& rows) {
    beginResetModel();
    rows_.clear();
    rows_.reserve(static_cast<int>(rows.size()));
    for (const auto& r : rows) {
        rows_.push_back(Item{toQString(r.severity), toQString(r.code), toQString(r.message)});
    }
    endResetModel();
    emit countChanged();
}

DtrModel::DtrModel(QObject* parent) : QAbstractTableModel(parent) {}

int DtrModel::rowCount(const QModelIndex& parent) const {
    return parent.isValid() ? 0 : view_rows_.size();
}

int DtrModel::columnCount(const QModelIndex& parent) const {
    return parent.isValid() ? 0 : ColCount;
}

QVariant DtrModel::headerData(int section, Qt::Orientation orientation, int role) const {
    if (orientation != Qt::Horizontal || role != Qt::DisplayRole) {
        return {};
    }
    QString title;
    switch (section) {
    case ColDate: title = QStringLiteral("Date"); break;
    case ColEmployeeId: title = QStringLiteral("ID"); break;
    case ColEmployeeName: title = QStringLiteral("Name"); break;
    case ColAmIn: title = QStringLiteral("AM In"); break;
    case ColAmOut: title = QStringLiteral("AM Out"); break;
    case ColPmIn: title = QStringLiteral("PM In"); break;
    case ColPmOut: title = QStringLiteral("PM Out"); break;
    case ColOtAmIn: title = QStringLiteral("OT AM In"); break;
    case ColOtAmOut: title = QStringLiteral("OT AM Out"); break;
    case ColOtPmIn: title = QStringLiteral("OT PM In"); break;
    case ColOtPmOut: title = QStringLiteral("OT PM Out"); break;
    case ColTotalHours: title = QStringLiteral("Hours"); break;
    case ColStatus: title = QStringLiteral("Status"); break;
    default: return {};
    }
    if (columnKeyFor(section) == sort_column_) {
        title += sort_ascending_ ? QStringLiteral(" ▲") : QStringLiteral(" ▼");
    }
    return title;
}

QString DtrModel::columnKeyFor(int column) const {
    switch (column) {
    case ColDate: return QStringLiteral("date");
    case ColEmployeeId: return QStringLiteral("employeeId");
    case ColEmployeeName: return QStringLiteral("employeeName");
    case ColAmIn: return QStringLiteral("amIn");
    case ColAmOut: return QStringLiteral("amOut");
    case ColPmIn: return QStringLiteral("pmIn");
    case ColPmOut: return QStringLiteral("pmOut");
    case ColOtAmIn: return QStringLiteral("otAmIn");
    case ColOtAmOut: return QStringLiteral("otAmOut");
    case ColOtPmIn: return QStringLiteral("otPmIn");
    case ColOtPmOut: return QStringLiteral("otPmOut");
    case ColTotalHours: return QStringLiteral("totalHours");
    case ColStatus: return QStringLiteral("status");
    default: return QStringLiteral("date");
    }
}

QVariant DtrModel::data(const QModelIndex& index, int role) const {
    if (!index.isValid() || index.row() < 0 || index.row() >= view_rows_.size()) {
        return {};
    }
    const Item& item = view_rows_[index.row()];
    if (role == Qt::DisplayRole) {
        auto dashOr = [](const QString& v) { return v.isEmpty() ? QStringLiteral("-") : v; };
        switch (index.column()) {
        case ColDate: return item.date;
        case ColEmployeeId: return item.employeeId;
        case ColEmployeeName: return item.employeeName;
        case ColAmIn: return dashOr(item.amIn);
        case ColAmOut: return dashOr(item.amOut);
        case ColPmIn: return dashOr(item.pmIn);
        case ColPmOut: return dashOr(item.pmOut);
        case ColOtAmIn: return dashOr(item.otAmIn);
        case ColOtAmOut: return dashOr(item.otAmOut);
        case ColOtPmIn: return dashOr(item.otPmIn);
        case ColOtPmOut: return dashOr(item.otPmOut);
        case ColTotalHours: return dashOr(item.totalHours);
        case ColStatus: return item.status;
        default: return {};
        }
    }
    switch (role) {
    case DateRole: return item.date;
    case EmployeeIdRole: return item.employeeId;
    case EmployeeNameRole: return item.employeeName;
    case AmInRole: return item.amIn;
    case AmOutRole: return item.amOut;
    case PmInRole: return item.pmIn;
    case PmOutRole: return item.pmOut;
    case OtAmInRole: return item.otAmIn;
    case OtAmOutRole: return item.otAmOut;
    case OtPmInRole: return item.otPmIn;
    case OtPmOutRole: return item.otPmOut;
    case TotalHoursRole: return item.totalHours;
    case PunchCountRole: return item.punchCount;
    case StatusRole: return item.status;
    case HasIssueRole: return item.hasIssue;
    default: return {};
    }
}

QHash<int, QByteArray> DtrModel::roleNames() const {
    return {
        {Qt::DisplayRole, "display"},
        {DateRole, "date"},
        {EmployeeIdRole, "employeeId"},
        {EmployeeNameRole, "employeeName"},
        {AmInRole, "amIn"},
        {AmOutRole, "amOut"},
        {PmInRole, "pmIn"},
        {PmOutRole, "pmOut"},
        {OtAmInRole, "otAmIn"},
        {OtAmOutRole, "otAmOut"},
        {OtPmInRole, "otPmIn"},
        {OtPmOutRole, "otPmOut"},
        {TotalHoursRole, "totalHours"},
        {PunchCountRole, "punchCount"},
        {StatusRole, "status"},
        {HasIssueRole, "hasIssue"},
    };
}

void DtrModel::setRows(const rust::Vec<DtrDailyRowItem>& rows, const QString& exact_employee_id) {
    all_rows_.clear();
    all_rows_.reserve(static_cast<int>(rows.size()));
    for (const auto& r : rows) {
        all_rows_.push_back(Item{
            toQString(r.date),
            toQString(r.employee_id),
            toQString(r.employee_name),
            toQString(r.am_in),
            toQString(r.am_out),
            toQString(r.pm_in),
            toQString(r.pm_out),
            toQString(r.ot_am_in),
            toQString(r.ot_am_out),
            toQString(r.ot_pm_in),
            toQString(r.ot_pm_out),
            toQString(r.total_hours),
            static_cast<int>(r.punch_count),
            toQString(r.status),
            r.has_issue,
        });
    }
    exact_employee_id_ = exact_employee_id.trimmed();
    rebuildView();
}

void DtrModel::setSortColumn(const QString& column, bool ascending) {
    if (sort_column_ == column && sort_ascending_ == ascending) {
        return;
    }
    sort_column_ = column;
    sort_ascending_ = ascending;
    emit filterChanged();
    emit headerDataChanged(Qt::Horizontal, 0, ColCount - 1);
    rebuildView();
}

void DtrModel::rebuildView() {
    beginResetModel();
    view_rows_.clear();
    for (const Item& item : all_rows_) {
        if (!exact_employee_id_.isEmpty() && item.employeeId != exact_employee_id_) {
            continue;
        }
        view_rows_.push_back(item);
    }

    std::stable_sort(view_rows_.begin(), view_rows_.end(), [this](const Item& a, const Item& b) {
        int cmp = 0;
        if (sort_column_ == QLatin1String("date")) {
            cmp = QString::compare(a.date, b.date, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("employeeId")) {
            cmp = compareNaturalId(a.employeeId, b.employeeId);
        } else if (sort_column_ == QLatin1String("employeeName")) {
            cmp = QString::compare(a.employeeName, b.employeeName, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("amIn")) {
            cmp = QString::compare(a.amIn, b.amIn, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("amOut")) {
            cmp = QString::compare(a.amOut, b.amOut, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("pmIn")) {
            cmp = QString::compare(a.pmIn, b.pmIn, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("pmOut")) {
            cmp = QString::compare(a.pmOut, b.pmOut, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("otAmIn")) {
            cmp = QString::compare(a.otAmIn, b.otAmIn, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("otAmOut")) {
            cmp = QString::compare(a.otAmOut, b.otAmOut, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("otPmIn")) {
            cmp = QString::compare(a.otPmIn, b.otPmIn, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("otPmOut")) {
            cmp = QString::compare(a.otPmOut, b.otPmOut, Qt::CaseInsensitive);
        } else if (sort_column_ == QLatin1String("totalHours")) {
            const double ha = a.totalHours.isEmpty() ? -1.0 : a.totalHours.toDouble();
            const double hb = b.totalHours.isEmpty() ? -1.0 : b.totalHours.toDouble();
            cmp = (ha < hb) ? -1 : (ha > hb ? 1 : 0);
        } else if (sort_column_ == QLatin1String("punchCount")) {
            cmp = (a.punchCount < b.punchCount) ? -1 : (a.punchCount > b.punchCount ? 1 : 0);
        } else if (sort_column_ == QLatin1String("status")) {
            cmp = QString::compare(a.status, b.status, Qt::CaseInsensitive);
        }
        if (cmp == 0) {
            cmp = QString::compare(a.date, b.date, Qt::CaseInsensitive);
        }
        if (cmp == 0) {
            cmp = compareNaturalId(a.employeeId, b.employeeId);
        }
        return sort_ascending_ ? (cmp < 0) : (cmp > 0);
    });

    endResetModel();
    emit countChanged();
}

DtrIssueModel::DtrIssueModel(QObject* parent) : QAbstractListModel(parent) {}

int DtrIssueModel::rowCount(const QModelIndex& parent) const {
    return parent.isValid() ? 0 : rows_.size();
}

QVariant DtrIssueModel::data(const QModelIndex& index, int role) const {
    if (!index.isValid() || index.row() < 0 || index.row() >= rows_.size()) {
        return {};
    }
    const Item& item = rows_[index.row()];
    switch (role) {
    case SeverityRole: return item.severity;
    case CodeRole: return item.code;
    case DateRole: return item.date;
    case EmployeeIdRole: return item.employeeId;
    case MessageRole: return item.message;
    default: return {};
    }
}

QHash<int, QByteArray> DtrIssueModel::roleNames() const {
    return {
        {SeverityRole, "severity"},
        {CodeRole, "code"},
        {DateRole, "date"},
        {EmployeeIdRole, "employeeId"},
        {MessageRole, "message"},
    };
}

void DtrIssueModel::setRows(const rust::Vec<DtrIssueItem>& rows) {
    beginResetModel();
    rows_.clear();
    rows_.reserve(static_cast<int>(rows.size()));
    for (const auto& r : rows) {
        rows_.push_back(Item{
            toQString(r.severity),
            toQString(r.code),
            toQString(r.date),
            toQString(r.employee_id),
            toQString(r.message),
        });
    }
    endResetModel();
    emit countChanged();
}

ConfigCheckModel::ConfigCheckModel(QObject* parent) : QAbstractListModel(parent) {}

int ConfigCheckModel::rowCount(const QModelIndex& parent) const {
    return parent.isValid() ? 0 : rows_.size();
}

QVariant ConfigCheckModel::data(const QModelIndex& index, int role) const {
    if (!index.isValid() || index.row() < 0 || index.row() >= rows_.size()) {
        return {};
    }
    const Item& item = rows_[index.row()];
    switch (role) {
    case SeverityRole: return item.severity;
    case CategoryRole: return item.category;
    case CodeRole: return item.code;
    case TitleRole: return item.title;
    case DetailRole: return item.detail;
    default: return {};
    }
}

QHash<int, QByteArray> ConfigCheckModel::roleNames() const {
    return {
        {SeverityRole, "severity"},
        {CategoryRole, "category"},
        {CodeRole, "code"},
        {TitleRole, "title"},
        {DetailRole, "detail"},
    };
}

void ConfigCheckModel::setRows(const rust::Vec<ConfigCheckView>& rows) {
    beginResetModel();
    rows_.clear();
    rows_.reserve(static_cast<int>(rows.size()));
    for (const auto& r : rows) {
        rows_.push_back(Item{
            toQString(r.severity),
            toQString(r.category),
            toQString(r.code),
            toQString(r.title),
            toQString(r.detail),
        });
    }
    endResetModel();
    emit countChanged();
}

CsvPreviewModel::CsvPreviewModel(QObject* parent) : QAbstractListModel(parent) {}

int CsvPreviewModel::rowCount(const QModelIndex& parent) const {
    return parent.isValid() ? 0 : rows_.size();
}

QVariant CsvPreviewModel::data(const QModelIndex& index, int role) const {
    if (!index.isValid() || index.row() < 0 || index.row() >= rows_.size()) {
        return {};
    }
    const Item& item = rows_[index.row()];
    switch (role) {
    case RowNumberRole: return item.rowNumber;
    case ActionRole: return item.action;
    case UidRole: return item.uid;
    case UserIdRole: return item.userId;
    case NameRole: return item.name;
    case RoleLabelRole: return item.roleLabel;
    case MessageRole: return item.message;
    default: return {};
    }
}

QHash<int, QByteArray> CsvPreviewModel::roleNames() const {
    return {
        {RowNumberRole, "rowNumber"},
        {ActionRole, "action"},
        {UidRole, "uid"},
        {UserIdRole, "userId"},
        {NameRole, "name"},
        {RoleLabelRole, "roleLabel"},
        {MessageRole, "message"},
    };
}

void CsvPreviewModel::setRows(const rust::Vec<CsvPreviewRowItem>& rows) {
    beginResetModel();
    rows_.clear();
    rows_.reserve(static_cast<int>(rows.size()));
    for (const auto& r : rows) {
        rows_.push_back(Item{
            static_cast<int>(r.row_number),
            toQString(r.action),
            static_cast<int>(r.uid),
            toQString(r.user_id),
            toQString(r.name),
            toQString(r.role_label),
            toQString(r.message),
        });
    }
    endResetModel();
    emit countChanged();
}

void CsvPreviewModel::clear() {
    beginResetModel();
    rows_.clear();
    endResetModel();
    emit countChanged();
}

DriveListModel::DriveListModel(QObject* parent) : QAbstractListModel(parent) {}

int DriveListModel::rowCount(const QModelIndex& parent) const {
    return parent.isValid() ? 0 : rows_.size();
}

QVariant DriveListModel::data(const QModelIndex& index, int role) const {
    if (!index.isValid() || index.row() < 0 || index.row() >= rows_.size()) {
        return {};
    }
    const Item& item = rows_[index.row()];
    switch (role) {
    case PathRole: return item.path;
    case LabelRole: return item.label;
    case FsTypeRole: return item.fsType;
    case IsFat32Role: return item.isFat32;
    case HasUserDatRole: return item.hasUserDat;
    default: return {};
    }
}

QHash<int, QByteArray> DriveListModel::roleNames() const {
    return {
        {PathRole, "path"},
        {LabelRole, "label"},
        {FsTypeRole, "fsType"},
        {IsFat32Role, "isFat32"},
        {HasUserDatRole, "hasUserDat"},
    };
}

void DriveListModel::setRows(const rust::Vec<DriveInfo>& rows) {
    beginResetModel();
    rows_.clear();
    rows_.reserve(static_cast<int>(rows.size()));
    for (const auto& r : rows) {
        rows_.push_back(Item{
            toQString(r.path),
            toQString(r.label),
            toQString(r.fs_type),
            r.is_fat32,
            r.has_user_dat,
        });
    }
    endResetModel();
    emit countChanged();
}

QVariantMap DriveListModel::rowAt(int index) const {
    if (index < 0 || index >= rows_.size()) {
        return {};
    }
    const Item& item = rows_[index];
    return {
        {QStringLiteral("path"), item.path},
        {QStringLiteral("label"), item.label},
        {QStringLiteral("fsType"), item.fsType},
        {QStringLiteral("isFat32"), item.isFat32},
        {QStringLiteral("hasUserDat"), item.hasUserDat},
    };
}

} // namespace bk100
