module Main where

import Data.Eq (class Eq)
import Data.Newtype (class Newtype)

type Labelled = (x :: Int)

data Phantom (r :: Row Type) = Phantom
type Aliased = Phantom Labelled

newtype Wrapper = Wrapper (Record Labelled)

class Tagged (r :: Row Type) a
instance Tagged r Int

newtype Count = Count Int

derive instance Eq Aliased
derive instance Newtype Wrapper _
derive newtype instance Tagged Labelled Count
