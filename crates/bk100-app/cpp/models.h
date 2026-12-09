#pragma once

#include "bk100-app/src/bridge.rs.h"

#include <QAbstractListModel>
#include <QAbstractTableModel>
#include <QSet>
#include <QString>
#include <QVariantList>
#include <QVariantMap>
#include <QVector>

namespace bk100 {

class EmployeeModel : public QAbstractTableModel {
    Q_OBJECT
    Q_PROPERTY(int count READ rowCount NOTIFY countChanged)
    Q_PROPERTY(int selectedCount READ selectedCount NOTIFY selectionChanged)
    Q_PROPERTY(int activeIndex READ activeIndex NOTIFY selectionChanged)
    Q_PROPERTY(QString searchQuery READ searchQuery NOTIFY filterChanged)
    Q_PROPERTY(QString sortColumn READ sortColumn NOTIFY filterChanged)
    Q_PROPERTY(bool sortAscending READ sortAscending NOTIFY filterChanged)

public:
    enum Columns {
        ColUserId = 0,
        ColName = 1,
        ColFullLegalName = 2,
        ColRole = 3,
        ColBiometrics = 4,
        ColStatus = 5,
        ColCount = 6,
    };

    enum Roles {
        UidRole = Qt::UserRole + 1,
        UserIdRole,
        NameRole,
        FullLegalNameRole,
        PrivilegeRole,
        RoleLabelRole,
        PasswordRole,
        CardRole,
        GroupRole,
        BiometricsRole,
        BiometricsTechRole,
        HasBiometricsRole,
        StatusRole,
        HasErrorRole,
        HasWarningRole,
        HexDumpRole,
        IsSelectedRole,
    };

    explicit EmployeeModel(QObject* parent = nullptr);

    int rowCount(const QModelIndex& parent = QModelIndex()) const override;
    int columnCount(const QModelIndex& parent = QModelIndex()) const override;
    QVariant data(const QModelIndex& index, int role = Qt::DisplayRole) const override;
    QVariant headerData(
        int section,
        Qt::Orientation orientation,
        int role = Qt::DisplayRole) const override;
    QHash<int, QByteArray> roleNames() const override;

    void setRows(const rust::Vec<EmployeeRow>& rows);
    void setSearchQuery(const QString& query);
    void setSortColumn(const QString& column, bool ascending);
    Q_INVOKABLE QString columnKeyFor(int column) const;

    QString searchQuery() const { return search_query_; }
    QString sortColumn() const { return sort_column_; }
    bool sortAscending() const { return sort_ascending_; }
    int selectedCount() const { return selected_uids_.size(); }
    int activeIndex() const { return active_index_; }

    Q_INVOKABLE QVariantMap rowAt(int index) const;
    Q_INVOKABLE int indexOfUid(int uid) const;
    Q_INVOKABLE void selectSingle(int index);
    Q_INVOKABLE void toggleSelect(int index);
    Q_INVOKABLE void selectRange(int index);
    Q_INVOKABLE void selectAll();
    Q_INVOKABLE void clearSelection();
    Q_INVOKABLE void ensureRowSelected(int index);
    Q_INVOKABLE QVariantList selectedUids() const;
    Q_INVOKABLE QString selectedUserIdsText() const;
    Q_INVOKABLE int selectedBiometricCount() const;
    Q_INVOKABLE QVariantMap firstSelectedRow() const;

signals:
    void countChanged();
    void filterChanged();
    void selectionChanged();

private:
    struct Item {
        int uid = 0;
        QString userId;
        QString name;
        QString fullLegalName;
        int privilege = 0;
        QString roleLabel;
        QString password;
        qulonglong card = 0;
        int group = 1;
        QString biometrics;
        QString biometricsTech;
        bool hasBiometrics = false;
        QString status;
        bool hasError = false;
        bool hasWarning = false;
        QString hexDump;
    };

    void rebuildView();
    void notifySelectionChanged();
    static QVariantMap toMap(const Item& item);

    QVector<Item> all_rows_;
    QVector<Item> view_rows_;
    QSet<int> selected_uids_;
    int anchor_index_ = -1;
    int active_index_ = -1;
    QString search_query_;
    QString sort_column_ = QStringLiteral("userId");
    bool sort_ascending_ = true;
};

class FindingModel : public QAbstractListModel {
    Q_OBJECT
    Q_PROPERTY(int count READ rowCount NOTIFY countChanged)

public:
    enum Roles {
        SeverityRole = Qt::UserRole + 1,
        CodeRole,
        MessageRole,
        UidRole,
        RowIndexRole,
    };

    explicit FindingModel(QObject* parent = nullptr);

    int rowCount(const QModelIndex& parent = QModelIndex()) const override;
    QVariant data(const QModelIndex& index, int role = Qt::DisplayRole) const override;
    QHash<int, QByteArray> roleNames() const override;

    void setRows(const rust::Vec<FindingItem>& rows);
    Q_INVOKABLE int firstProblemUid() const;

signals:
    void countChanged();

private:
    struct Item {
        QString severity;
        QString code;
        QString message;
        int uid = 0;
        int rowIndex = -1;
    };

    QVector<Item> rows_;
};

class FileInventoryModel : public QAbstractListModel {
    Q_OBJECT
    Q_PROPERTY(int count READ rowCount NOTIFY countChanged)

public:
    enum Roles {
        NameRole = Qt::UserRole + 1,
        SizeBytesRole,
    };

    explicit FileInventoryModel(QObject* parent = nullptr);

    int rowCount(const QModelIndex& parent = QModelIndex()) const override;
    QVariant data(const QModelIndex& index, int role = Qt::DisplayRole) const override;
    QHash<int, QByteArray> roleNames() const override;

    void setRows(const rust::Vec<FileInventoryItem>& rows);

signals:
    void countChanged();

private:
    struct Item {
        QString name;
        qulonglong sizeBytes = 0;
    };

    QVector<Item> rows_;
};

class PreflightModel : public QAbstractListModel {
    Q_OBJECT
    Q_PROPERTY(int count READ rowCount NOTIFY countChanged)

public:
    enum Roles {
        SeverityRole = Qt::UserRole + 1,
        CodeRole,
        MessageRole,
    };

    explicit PreflightModel(QObject* parent = nullptr);

    int rowCount(const QModelIndex& parent = QModelIndex()) const override;
    QVariant data(const QModelIndex& index, int role = Qt::DisplayRole) const override;
    QHash<int, QByteArray> roleNames() const override;

    void setRows(const rust::Vec<PreflightItem>& rows);

signals:
    void countChanged();

private:
    struct Item {
        QString severity;
        QString code;
        QString message;
    };

    QVector<Item> rows_;
};

class DtrModel : public QAbstractTableModel {
    Q_OBJECT
    Q_PROPERTY(int count READ rowCount NOTIFY countChanged)
    Q_PROPERTY(QString sortColumn READ sortColumn NOTIFY filterChanged)
    Q_PROPERTY(bool sortAscending READ sortAscending NOTIFY filterChanged)

public:
    enum Columns {
        ColDate = 0,
        ColEmployeeId = 1,
        ColEmployeeName = 2,
        ColAmIn = 3,
        ColAmOut = 4,
        ColPmIn = 5,
        ColPmOut = 6,
        ColOtAmIn = 7,
        ColOtAmOut = 8,
        ColOtPmIn = 9,
        ColOtPmOut = 10,
        ColTotalHours = 11,
        ColStatus = 12,
        ColCount = 13,
    };

    enum Roles {
        DateRole = Qt::UserRole + 1,
        EmployeeIdRole,
        EmployeeNameRole,
        AmInRole,
        AmOutRole,
        PmInRole,
        PmOutRole,
        OtAmInRole,
        OtAmOutRole,
        OtPmInRole,
        OtPmOutRole,
        TotalHoursRole,
        PunchCountRole,
        StatusRole,
        HasIssueRole,
    };

    explicit DtrModel(QObject* parent = nullptr);

    int rowCount(const QModelIndex& parent = QModelIndex()) const override;
    int columnCount(const QModelIndex& parent = QModelIndex()) const override;
    QVariant data(const QModelIndex& index, int role = Qt::DisplayRole) const override;
    QVariant headerData(
        int section,
        Qt::Orientation orientation,
        int role = Qt::DisplayRole) const override;
    QHash<int, QByteArray> roleNames() const override;

    void setRows(const rust::Vec<DtrDailyRowItem>& rows, const QString& exact_employee_id);
    void setSortColumn(const QString& column, bool ascending);
    Q_INVOKABLE QString columnKeyFor(int column) const;

    QString sortColumn() const { return sort_column_; }
    bool sortAscending() const { return sort_ascending_; }

signals:
    void countChanged();
    void filterChanged();

private:
    struct Item {
        QString date;
        QString employeeId;
        QString employeeName;
        QString amIn;
        QString amOut;
        QString pmIn;
        QString pmOut;
        QString otAmIn;
        QString otAmOut;
        QString otPmIn;
        QString otPmOut;
        QString totalHours;
        int punchCount = 0;
        QString status;
        bool hasIssue = false;
    };

    void rebuildView();

    QVector<Item> all_rows_;
    QVector<Item> view_rows_;
    QString exact_employee_id_;
    QString sort_column_ = QStringLiteral("date");
    bool sort_ascending_ = true;
};

class DtrIssueModel : public QAbstractListModel {
    Q_OBJECT
    Q_PROPERTY(int count READ rowCount NOTIFY countChanged)

public:
    enum Roles {
        SeverityRole = Qt::UserRole + 1,
        CodeRole,
        DateRole,
        EmployeeIdRole,
        MessageRole,
    };

    explicit DtrIssueModel(QObject* parent = nullptr);

    int rowCount(const QModelIndex& parent = QModelIndex()) const override;
    QVariant data(const QModelIndex& index, int role = Qt::DisplayRole) const override;
    QHash<int, QByteArray> roleNames() const override;

    void setRows(const rust::Vec<DtrIssueItem>& rows);

signals:
    void countChanged();

private:
    struct Item {
        QString severity;
        QString code;
        QString date;
        QString employeeId;
        QString message;
    };

    QVector<Item> rows_;
};

class ConfigCheckModel : public QAbstractListModel {
    Q_OBJECT
    Q_PROPERTY(int count READ rowCount NOTIFY countChanged)

public:
    enum Roles {
        SeverityRole = Qt::UserRole + 1,
        CategoryRole,
        CodeRole,
        TitleRole,
        DetailRole,
    };

    explicit ConfigCheckModel(QObject* parent = nullptr);

    int rowCount(const QModelIndex& parent = QModelIndex()) const override;
    QVariant data(const QModelIndex& index, int role = Qt::DisplayRole) const override;
    QHash<int, QByteArray> roleNames() const override;

    void setRows(const rust::Vec<ConfigCheckView>& rows);

signals:
    void countChanged();

private:
    struct Item {
        QString severity;
        QString category;
        QString code;
        QString title;
        QString detail;
    };

    QVector<Item> rows_;
};

class CsvPreviewModel : public QAbstractListModel {
    Q_OBJECT
    Q_PROPERTY(int count READ rowCount NOTIFY countChanged)

public:
    enum Roles {
        RowNumberRole = Qt::UserRole + 1,
        ActionRole,
        UidRole,
        UserIdRole,
        NameRole,
        RoleLabelRole,
        MessageRole,
    };

    explicit CsvPreviewModel(QObject* parent = nullptr);

    int rowCount(const QModelIndex& parent = QModelIndex()) const override;
    QVariant data(const QModelIndex& index, int role = Qt::DisplayRole) const override;
    QHash<int, QByteArray> roleNames() const override;

    void setRows(const rust::Vec<CsvPreviewRowItem>& rows);
    void clear();

signals:
    void countChanged();

private:
    struct Item {
        int rowNumber = 0;
        QString action;
        int uid = 0;
        QString userId;
        QString name;
        QString roleLabel;
        QString message;
    };

    QVector<Item> rows_;
};

class DriveListModel : public QAbstractListModel {
    Q_OBJECT
    Q_PROPERTY(int count READ rowCount NOTIFY countChanged)

public:
    enum Roles {
        PathRole = Qt::UserRole + 1,
        LabelRole,
        FsTypeRole,
        IsFat32Role,
        HasUserDatRole,
    };

    explicit DriveListModel(QObject* parent = nullptr);

    int rowCount(const QModelIndex& parent = QModelIndex()) const override;
    QVariant data(const QModelIndex& index, int role = Qt::DisplayRole) const override;
    QHash<int, QByteArray> roleNames() const override;

    void setRows(const rust::Vec<DriveInfo>& rows);
    Q_INVOKABLE QVariantMap rowAt(int index) const;

signals:
    void countChanged();

private:
    struct Item {
        QString path;
        QString label;
        QString fsType;
        bool isFat32 = false;
        bool hasUserDat = false;
    };

    QVector<Item> rows_;
};

} // namespace bk100
