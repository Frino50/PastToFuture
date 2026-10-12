package
{
   import Game.System.GameObject.Ammo.MagicDark;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4439")]
   public dynamic class magic_dark_mc extends MagicDark
   {
      
      public function magic_dark_mc()
      {
         super();
         addFrameScript(39,this.frame40);
      }
      
      internal function frame40() : *
      {
         stop();
      }
   }
}

