package
{
   import Game.System.GameObject.Character.ZBuildPortal;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5514")]
   public dynamic class portal_hell_mc extends ZBuildPortal
   {
      
      public function portal_hell_mc()
      {
         super();
         addFrameScript(4,this.frame5,9,this.frame10,33,this.frame34);
      }
      
      internal function frame5() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame10() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame34() : *
      {
         stop();
      }
   }
}

