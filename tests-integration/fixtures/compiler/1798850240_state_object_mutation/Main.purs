module Main where

import Prelude

import Control.Monad.ST (ST)
import Foreign.Object as Object
import Foreign.Object.ST as Mutable

update
  :: forall h
   . (Int -> String)
  -> (Int -> Int)
  -> (Int -> Mutable.STObject h Int)
  -> ST h (Mutable.STObject h Int)
update key value object = do
  target <- Mutable.poke (key 1) (value 2) (object 3)
  Mutable.delete (key 4) target

chain :: (Int -> Int) -> Object.Object Int
chain f = Object.runST
  (Mutable.new >>= Mutable.poke "a" (f 2) >>= Mutable.poke "b" 1 >>= Mutable.delete "a")
