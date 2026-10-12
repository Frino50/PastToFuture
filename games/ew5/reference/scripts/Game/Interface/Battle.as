package Game.Interface
{
   import Game.System.Battle.*;
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.Event;
   import flash.events.MouseEvent;
   
   public class Battle extends MovieClip
   {
      
      public var unit5:MovieClip;
      
      public var unit6:MovieClip;
      
      public var spell1:MovieClip;
      
      public var btn_retreat:SimpleButton;
      
      public var spell2:MovieClip;
      
      public var danger:MovieClip;
      
      public var spell3:MovieClip;
      
      public var hero:MovieClip;
      
      public var btn_forward:SimpleButton;
      
      public var spell4:MovieClip;
      
      public var scrollmap:MovieClip;
      
      public var mana:MovieClip;
      
      public var areaclick:MovieClip;
      
      public var unit1:MovieClip;
      
      public var btn_forward2:SimpleButton;
      
      public var unit2:MovieClip;
      
      public var unit3:MovieClip;
      
      public var btn_menu:SimpleButton;
      
      public var btn_retreat2:SimpleButton;
      
      public var unit4:MovieClip;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var bSys:*;
      
      public function Battle()
      {
         super();
      }
      
      public function init(param1:*, param2:int = 1) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.btn_menu.addEventListener(MouseEvent.CLICK,this.menuClick,false,0,true);
         this.btn_forward.addEventListener(MouseEvent.CLICK,this.forwardClick,false,0,true);
         this.btn_retreat.addEventListener(MouseEvent.CLICK,this.retreatClick,false,0,true);
         this.btn_forward2.addEventListener(MouseEvent.CLICK,this.forward2Click,false,0,true);
         this.btn_retreat2.addEventListener(MouseEvent.CLICK,this.retreat2Click,false,0,true);
         this.mGF.stageRoot.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         this.bSys = new BattleSystem(this.mGF,this);
         this.bSys.init(param2);
         trace("init battle ... ok !");
      }
      
      public function destroy() : *
      {
         if(this.bSys)
         {
            this.bSys.destroy();
            this.bSys = null;
         }
         this.btn_menu.removeEventListener(MouseEvent.CLICK,this.menuClick);
         this.btn_forward.removeEventListener(MouseEvent.CLICK,this.forwardClick);
         this.btn_retreat.removeEventListener(MouseEvent.CLICK,this.retreatClick);
         this.btn_forward2.removeEventListener(MouseEvent.CLICK,this.forward2Click);
         this.btn_retreat2.removeEventListener(MouseEvent.CLICK,this.retreat2Click);
         this.mGF.stageRoot.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy battle ... ok !");
      }
      
      private function menuClick(param1:MouseEvent) : void
      {
         if(this.bSys)
         {
            this.bSys.showBattleMenu();
         }
      }
      
      private function forwardClick(param1:MouseEvent) : void
      {
         if(this.bSys)
         {
            this.bSys.playerMgr.moveAllMarch();
         }
      }
      
      private function retreatClick(param1:MouseEvent) : void
      {
         if(this.bSys)
         {
            this.bSys.playerMgr.moveAllRetreat();
         }
      }
      
      private function forward2Click(param1:MouseEvent) : void
      {
         if(this.bSys)
         {
            this.bSys.playerMgr.moveAllMarchSelected();
         }
      }
      
      private function retreat2Click(param1:MouseEvent) : void
      {
         if(this.bSys)
         {
            this.bSys.playerMgr.moveAllRetreatSelected();
         }
      }
      
      private function frameHandle(param1:Event) : void
      {
         var _loc2_:* = undefined;
         if(this.bSys)
         {
            this.bSys.update();
            if(this.bSys.quit)
            {
               _loc2_ = new worldmap_mc();
               _loc2_.init(this.mGF);
               this.destroy();
               return;
            }
         }
      }
   }
}

