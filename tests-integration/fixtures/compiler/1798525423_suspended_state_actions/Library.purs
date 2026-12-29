-- @inline export suspendAction(..).suspend arity=1
module Library where

import Prelude

import Data.Function.Uncurried (Fn3, Fn4, mkFn4, runFn3)
import Data.Tuple (Tuple(..))

newtype Action w = Action (Fn4 Unit Int ((Unit -> Int) -> Int) (Fn3 Int Int w Int) Int)

class Suspend a where
  suspend :: (Int -> Tuple Int Int) -> a

instance suspendAction :: Monoid w => Suspend (Action w) where
  suspend step = Action (mkFn4 \_ s more done ->
    more \_ -> case step s of
      Tuple value next -> runFn3 done next value (mempty <> mempty))

newtype State = State (Action Unit)

derive newtype instance Suspend State
