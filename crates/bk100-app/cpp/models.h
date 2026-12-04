#pragma once

#include "bk100-app/src/bridge.rs.h"

#include <QAbstractListModel>
#include <QString>
#include <QVariantMap>
#include <QVector>

namespace bk100 {

class EmployeeModel : public QAbstractListModel {
    Q_OBJECT
    Q_PROPERTY(int count READ rowCount NOTIFY countChanged)
    Q_PROPERTY(QString searchQuery READ searchQuery NOTIFY filterChanged)
    Q_PROPERTY(QString sortColumn READ sortColumn NOTIFY filterChanged)
    Q_PROPERTY(bool sortAscending READ sortAscending NOTIFY filterChanged)

public:
    enum Roles {
        UidRole = Qt::UserRole + 1,
        UserIdRole,
        NameRole,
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
    };

    explicit EmployeeModel(QObject* parent = nullptr);

    int rowCount(const QModelIndex& parent = QModelIndex()) const override;
    QVariant data(const QModelIndex& index, int role = Qt::DisplayRole) const override;
    QHash<int, QByteArray> roleNames() const override;

    void setRows(const rust::Vec<EmployeeRow>& rows);
    void setSearchQuery(const QString& query);
    void setSortColumn(const QString& column, bool ascending);

    QString searchQuery() const { return search_query_; }
    QString sortColumn() const { return sort_column_; }
    bool sortAscending() const { return sort_ascending_; }

    Q_INVOKABLE QVariantMap rowAt(int index) const;
    Q_INVOKABLE int indexOfUid(int uid) const;

signals:
    void countChanged();
    void filterChanged();

private:
    struct Item {
        int uid = 0;
        QString userId;
        QString name;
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
    static QVariantMap toMap(const Item& item);

    QVector<Item> all_rows_;
    QVector<Item> view_rows_;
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

class DtrModel : public QAbstractListModel {
    Q_OBJECT
    Q_PROPERTY(int count READ rowCount NOTIFY countChanged)
    Q_PROPERTY(QString sortColumn READ sortColumn NOTIFY filterChanged)
    Q_PROPERTY(bool sortAscending READ sortAscending NOTIFY filterChanged)

public:
    enum Roles {
        DateRole = Qt::UserRole + 1,
        EmployeeIdRole,
        EmployeeNameRole,
        AmInRole,
        AmOutRole,
        PmInRole,
        PmOutRole,
        OtInRole,
        OtOutRole,
        TotalHoursRole,
        PunchCountRole,
        StatusRole,
        HasIssueRole,
    };

    explicit DtrModel(QObject* parent = nullptr);

    int rowCount(const QModelIndex& parent = QModelIndex()) const override;
    QVariant data(const QModelIndex& index, int role = Qt::DisplayRole) const override;
    QHash<int, QByteArray> roleNames() const override;

    void setRows(const rust::Vec<DtrDailyRowItem>& rows, const QString& exact_employee_id);
    void setSortColumn(const QString& column, bool ascending);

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
        QString otIn;
        QString otOut;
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
