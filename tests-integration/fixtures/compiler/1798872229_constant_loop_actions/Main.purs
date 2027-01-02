module Main where

import Prelude

import Control.Monad.ST (ST, for)
import Control.Monad.ST.Ref (STRef, modify)
import Effect (Effect, foreachE)
import Effect.Ref as Ref

range :: forall h. STRef h Int -> (Unit -> Int) -> ST h Unit
range ref step = for 0 3 (const (void (modify (add (step unit)) ref)))

each :: Ref.Ref Int -> Array Int -> Effect Unit
each ref xs = foreachE xs (const (Ref.modify_ (_ + 1) ref))
