module Main where

import Prelude

import Control.Monad.ST (ST)
import Foreign.Object (Object, freezeST)
import Foreign.Object.ST (STObject, new)

fresh :: forall h. ST h (Object Int)
fresh = do
  object <- new
  freezeST object

other :: forall h. STObject h Int -> ST h (Object Int)
other input = do
  _ <- new
  freezeST input
