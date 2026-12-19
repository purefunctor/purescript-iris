module Main where

import Cache (Cache)
import Iris.Effect (type (&), None, Services)

data Box :: Services -> Type
data Box services = Box

data Database = Database

data Logger = Logger

type Logging = Logger

type Bundled = Database & Logger

closed :: Box (Database & Cache Int)
closed = Box

reordered :: Box (Cache Int & Database)
reordered = closed

idempotent :: Box (Database & Database & Cache Int)
idempotent = closed

grouped :: Box ((Database & Logging) & (Cache Int & Logger))
grouped = Box

singleton :: Box Database
singleton = Box

empty :: Box None
empty = Box

emptyUnion :: Box (None & Database)
emptyUnion = singleton

extend :: forall r. Box r -> Box (Database & r)
extend _ = Box

extended :: Box (Database & Logger)
extended = extend (Box :: Box Logger)

repeated :: Box (Database & Cache Int)
repeated = extend closed

polymorphic :: forall a r. Box (Cache a & r) -> Box r
polymorphic _ = Box

remaining = polymorphic closed

inferredArgument :: forall a. Box (Cache a) -> Box (Cache a & Logger)
inferredArgument _ = Box

inferred = inferredArgument (Box :: Box (Cache String))

bundled :: Box Bundled
bundled = extended

withLogger :: forall s. Box s -> Box (Logger & s)
withLogger _ = Box

sharedTail condition box = if condition then extend box else withLogger box
