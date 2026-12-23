module Main where

import Prim.Coerce (class Coercible)

foreign import data F :: Type -> Type

type role F nominal

data D a = D (F a)

newtype Age = Age Int

need :: Coercible (D Int) (D Age) => Int
need = 0

use :: Int
use = need
