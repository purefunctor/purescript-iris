module Main where

import Library (type (***))

type Three a b c = a
infixl 6 type Three as +++

data Pair a b = Pair
infixr 5 type Pair as \/

type First :: forall k l. k -> l -> Type -> k
type First a b c = a
infixr 5 type First as <#>

type Const a b = a
infixl 4 type Const as <<

type Mixed = Int +++ Int \/ String

type Repeated = Int +++ Int \/ Int +++ Int

type NestedLeft = Int +++ Int +++ Int

type NestedRight = Int <#> Boolean <#> String

type Dropped = String << Int <#> Int

type Imported = Int *** Int \/ String
