package
{
   import Game.System.GameObject.Character.Diablos;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1286")]
   public dynamic class diablos_mc extends Diablos
   {
      
      public function diablos_mc()
      {
         super();
         addFrameScript(54,this.frame55,155,this.frame156,237,this.frame238,335,this.frame336);
      }
      
      internal function frame55() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame156() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame238() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame336() : *
      {
         stop();
      }
   }
}

