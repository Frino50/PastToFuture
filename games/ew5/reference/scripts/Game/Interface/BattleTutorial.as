package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   
   public class BattleTutorial extends MovieClip
   {
      
      public var btn_next:SimpleButton;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var bSys:*;
      
      public function BattleTutorial()
      {
         super();
      }
      
      public function init(param1:*, param2:*) : *
      {
         this.mGF = param1;
         this.bSys = param2;
         this.dispCont = this.mGF.contMENU;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.btn_next.addEventListener(MouseEvent.CLICK,this.nextClick,false,0,true);
         this.gotoAndPlay(1);
         this.mGF.isPaused = true;
         trace("init tut ... ok !");
      }
      
      public function destroy() : *
      {
         this.bSys.playerMgr.setStateControlBattle();
         this.mGF.isPaused = false;
         this.btn_next.removeEventListener(MouseEvent.CLICK,this.nextClick);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy tut ... ok !");
      }
      
      private function nextClick(param1:MouseEvent) : void
      {
         if(this.currentFrame == this.totalFrames)
         {
            this.destroy();
         }
         else if(this.currentLabel == "part_1")
         {
            this.gotoAndPlay("part_2");
         }
         else if(this.currentLabel == "part_2")
         {
            this.gotoAndPlay("part_3");
         }
         else if(this.currentLabel == "part_3")
         {
            this.gotoAndPlay("part_4");
         }
         else if(this.currentLabel == "part_4")
         {
            this.gotoAndPlay("part_5");
         }
         else if(this.currentLabel == "part_5")
         {
            this.destroy();
         }
      }
   }
}

