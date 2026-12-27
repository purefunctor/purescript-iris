module HidingTypeReferences where

import Library hiding (MultiTy, TypeOnly) as Bare
import Library hiding (MultiTy(Ctor1, Ctor2, Ctor3)) as Exact
import Library hiding (MultiTy(Ctor3, Ctor2, Ctor1)) as Reordered
import ImportUnqualifiedExplicit hiding (MultiTy(Ctor1, Ctor3)) as ReExport
import LibraryExplicit hiding (Hidden) as Abstract
import OrderedExports hiding (Pair(First, Second)) as DeclarationOrder
import OrderedExports hiding (Pair(Second, First)) as ExportOrder
