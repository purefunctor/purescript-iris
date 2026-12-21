module Main where

import Iris.StyleX as StyleX

styles = StyleX.create
  { small: { fontSize: 13 }
  , large: { fontSize: 15 }
  }

layout :: Boolean -> String
layout large = (StyleX.props (case large of
                                true -> styles.large
                                false -> styles.small)).className

conditional :: Boolean -> String
conditional large = (StyleX.props
  if large then styles.large
  else styles.small).className
