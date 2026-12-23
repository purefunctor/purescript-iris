module Main where

data Dict :: (Type -> Constraint) -> Type
data Dict c = Dict

class Lookup a b | a -> b

instance Lookup String Int

need :: forall (c :: Type -> Constraint) a b. Lookup a b => c b => a -> Dict c -> Int
need _ _ = 0

use :: forall (c :: Type -> Constraint). c Int => Dict c -> Int
use dict = need "key" dict
