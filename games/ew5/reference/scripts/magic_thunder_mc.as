package
{
   import Game.System.GameObject.Ammo.MagicThunder;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4561")]
   public dynamic class magic_thunder_mc extends MagicThunder
   {
      
      public function magic_thunder_mc()
      {
         super();
         addFrameScript(10,this.frame11,18,this.frame19);
      }
      
      internal function frame11() : *
      {
         this.gotoAndPlay(5);
      }
      
      internal function frame19() : *
      {
         stop();
      }
   }
}

