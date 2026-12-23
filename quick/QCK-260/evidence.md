Change: QCK-260
Version: v0.1
Spec-Hash: 8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-20T14:13:00+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0001-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T14:13:00+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0002-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T14:13:00+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0003-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T14:13:00+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0004-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T14:13:00+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0005-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T14:13:02+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0006-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T14:13:03+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0007-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:07:08+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0008-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:07:08+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0009-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:07:08+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0010-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:07:08+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0011-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:07:08+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0012-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:07:19+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0013-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:07:25+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0014-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:20:44+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0015-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:20:46+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0016-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:20:46+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0017-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:20:46+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0018-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:20:46+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0019-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:20:46+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0020-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T15:20:46+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0021-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:16:39+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0022-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:16:42+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0023-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:16:42+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0024-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:16:42+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0025-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:16:42+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0026-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:16:42+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0027-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:16:42+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0028-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:38:38+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0029-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:38:41+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0030-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:38:41+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0031-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:38:41+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0032-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:38:41+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0033-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:38:41+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0034-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T16:38:41+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0035-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T17:45:52+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0036-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T17:45:54+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0037-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T17:45:54+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0038-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T17:45:54+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0039-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T17:45:54+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0040-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T17:45:55+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0041-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T17:45:55+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0042-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T18:18:50+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0043-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T18:18:52+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0044-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T18:18:53+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0045-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T18:18:53+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0046-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T18:18:53+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0047-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T18:18:53+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0048-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-20T18:18:53+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0049-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T14:37:34+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0050-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T14:37:37+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0051-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T14:37:37+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0052-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T14:37:37+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0053-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T14:37:37+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0054-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T14:37:37+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0055-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T14:37:37+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0056-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:35:22+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0057-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:35:25+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0058-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:35:25+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0059-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:35:25+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0060-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:35:25+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0061-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:35:25+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0062-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:35:25+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0063-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:43:58+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0064-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:44:00+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0065-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:44:01+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0066-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:44:01+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0067-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:44:01+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0068-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:44:01+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0069-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T15:44:01+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0070-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:06:22+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0071-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:06:25+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0072-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:06:25+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0073-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:06:25+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0074-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:06:25+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0075-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:06:25+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0076-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:06:25+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0077-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:29:15+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0078-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:29:18+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0079-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:29:18+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0080-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:29:18+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0081-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:29:18+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0082-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:29:18+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0083-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:29:18+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0084-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:54:37+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0085-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:54:40+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0086-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:54:40+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0087-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:54:40+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0088-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:54:40+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0089-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:54:40+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0090-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-21T16:54:40+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0091-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:21:49+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0092-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:21:52+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0093-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:21:52+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0094-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:21:52+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0095-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:21:52+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0096-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:21:52+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0097-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:21:52+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0098-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:57:53+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0099-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:57:56+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0100-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:57:56+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0101-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:57:56+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0102-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:57:56+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0103-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:57:56+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0104-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T12:57:56+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0105-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:42:11+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0106-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:42:13+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0107-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:42:13+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0108-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:42:13+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0109-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:42:13+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0110-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:42:14+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0111-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:42:14+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0112-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:49:11+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0113-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:49:13+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0114-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:49:13+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0115-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:49:13+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0116-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:49:14+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0117-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:49:14+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0118-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T14:49:14+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0119-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T15:26:39+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0120-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T15:26:41+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0121-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T15:26:42+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0122-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T15:26:42+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0123-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T15:26:42+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0124-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T15:26:42+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0125-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T15:26:42+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0126-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T16:46:23+00:00 V-001 **failed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=1；附件：evidence/0127-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T16:46:28+00:00 V-001 **failed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=1；附件：evidence/0128-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T16:46:34+00:00 V-001 **failed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=1；附件：evidence/0129-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T16:55:27+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0130-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T16:55:30+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0131-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T16:55:30+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0132-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T16:55:30+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0133-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T16:55:30+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0134-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T16:55:30+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0135-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-22T16:55:30+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0136-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T13:00:16+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0137-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T13:00:19+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0138-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T13:00:19+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0139-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T13:00:19+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0140-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T13:00:19+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0141-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T13:00:19+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0142-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T13:00:19+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0143-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:18:34+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0144-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:18:36+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0145-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:18:36+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0146-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:18:36+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0147-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:18:36+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0148-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:18:36+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0149-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:18:37+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0150-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:56:48+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0151-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:56:51+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0152-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:56:51+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0153-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:56:51+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0154-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:56:51+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0155-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:56:51+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0156-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T14:56:51+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0157-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:07:47+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0158-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:07:50+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0159-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:07:50+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0160-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:07:50+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0161-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:07:50+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0162-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:07:50+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0163-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:07:50+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0164-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:24:50+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0165-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:24:52+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0166-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:24:52+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0167-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:24:53+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0168-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:24:53+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0169-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:24:53+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0170-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:24:53+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0171-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:52:13+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0172-V-001.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:52:15+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0173-V-002.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:52:16+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0174-V-003.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:52:16+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "as_os_str() == \"文笔库\"", "crates/saobing-core/src/cast/scan_core.rs"] exit=0；附件：evidence/0175-V-004.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:52:16+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "novel_cast_recheck_ages", "crates/saobing-core/src/cast/reconcile.rs", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0176-V-005.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:52:16+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["grep", "-c", "cast_age_sync_book", "crates/saobing-core/src/cast/age.rs", "crates/saobing-core/src/novel/n08/with_cast_in_import.rs"] exit=0；附件：evidence/0177-V-006.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa

- 2026-12-23T16:52:16+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "__SRC__", "crates/saobing-core/src/cast/update.rs"] exit=0；附件：evidence/0178-V-007.txt；Spec：8af645948f4a05e903d7412fcc5ce205317819e10ab7bd1652847279c2445efa
