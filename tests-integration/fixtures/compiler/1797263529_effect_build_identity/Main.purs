module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect.Ref (Ref)
import Effect.Ref as Ref
import Iris.Effect.Build as Build
import Iris.Unique (Key)

invalid :: Build.Build () String { left :: Ref (Maybe Int), right :: Ref (Maybe String) }
invalid = do
  cell <- Build.memoize (Build.liftEffect (Ref.new Nothing))
  left <- cell
  right <- cell
  pure { left, right }

wrongKey :: Key (Ref (Maybe Int)) -> Build.Build () String (Ref (Maybe String))
wrongKey key = Build.sharedKeyed key (Build.liftEffect (Ref.new Nothing))
